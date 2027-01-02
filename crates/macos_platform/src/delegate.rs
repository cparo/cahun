//! Adds to the application delegate, the object that macOS asks and tells things about the whole program.
//!
//! The window toolkit's library winit sets a delegate of its own when it starts, and panics if it finds another
//! in its place. So its delegate stays, and gets a class that is derived from its own and takes two messages
//! more. This happens once winit has set it, and before macOS has finished starting the program, which is when it
//! sends the files that the program was started with.

#![allow(unsafe_code)] // The only module that may have unsafe code (ADR-0098).

use std::path::PathBuf;
use std::ptr::NonNull;
use std::sync::OnceLock;

use block2::RcBlock;
use objc2::runtime::{AnyClass, AnyObject, ClassBuilder, NSObject, Sel};
use objc2::{MainThreadMarker, sel};
use objc2_app_kit::{
    NSApplication, NSApplicationTerminateReply, NSApplicationWillFinishLaunchingNotification,
};
use objc2_foundation::{NSArray, NSNotification, NSNotificationCenter, NSURL};

/// What to do with what macOS sends.
struct Receiver {
    open: Box<dyn Fn(Vec<PathBuf>) + Send + Sync>,
    ask_to_quit: Box<dyn Fn() -> bool + Send + Sync>,
}

static RECEIVER: OnceLock<Receiver> = OnceLock::new();

/// From now on, `open` gets the files that macOS asks the program to open, each time at least one. Their paths are
/// untrusted.
///
/// macOS also asks `ask_to_quit` before it ends the program, and waits for [`answer_quit`]. If `ask_to_quit`
/// gives `false`, nobody is there to answer, and the program ends at once.
///
/// Must be called before the window toolkit starts. Only the first call counts.
pub fn connect(
    open: impl Fn(Vec<PathBuf>) + Send + Sync + 'static,
    ask_to_quit: impl Fn() -> bool + Send + Sync + 'static,
) {
    let receiver = Receiver {
        open: Box::new(open),
        ask_to_quit: Box::new(ask_to_quit),
    };
    if RECEIVER.set(receiver).is_err() {
        return;
    }
    let extend = RcBlock::new(|_: NonNull<NSNotification>| extend_delegate());
    // SAFETY: The name is a constant that AppKit sets before any of the program's code runs. The block has the
    // one parameter that this method passes. It holds nothing, so it may be sent to another thread. With no
    // queue, it runs on the thread that posts the notification, which for AppKit's own is the main thread.
    unsafe {
        // The observer is never removed, so it needs no keeping.
        NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
            Some(NSApplicationWillFinishLaunchingNotification),
            None,
            None,
            &extend,
        );
    }
}

/// Tells macOS whether it may end the program, after it asked. If not, it gives up, and so does a logout. Does
/// nothing when called from another thread than the main one.
pub fn answer_quit(may_quit: bool) {
    if let Some(main_thread) = MainThreadMarker::new() {
        NSApplication::sharedApplication(main_thread).replyToApplicationShouldTerminate(may_quit);
    }
}

/// Makes the application delegate take the two messages. Without a delegate, it changes nothing.
fn extend_delegate() {
    let Some(main_thread) = MainThreadMarker::new() else {
        return;
    };
    let application = NSApplication::sharedApplication(main_thread);
    let Some(delegate) = application.delegate() else {
        return;
    };
    let object: &AnyObject = (*delegate).as_ref();
    let Some(class) = extended_class(object.class()) else {
        return;
    };
    // SAFETY: The new class is derived from the object's own, adds no instance variables, and overrides no
    // method. Nothing else changes this object's class: winit does not, and this runs on the main thread, where
    // AppKit uses its delegate.
    unsafe { AnyObject::set_class(object, class) };
    // AppKit notes which messages a delegate takes when it is set, so it is set again. `delegate` keeps it
    // alive meanwhile.
    application.setDelegate(None);
    application.setDelegate(Some(&delegate));
}

/// A class derived from `class` that also takes the two messages, unless `class` takes them itself. `None` if this
/// was called before.
fn extended_class(class: &AnyClass) -> Option<&'static AnyClass> {
    let mut builder = ClassBuilder::new(c"CahunApplicationDelegate", class)?;
    let question = sel!(applicationShouldTerminate:);
    if class.instance_method(question).is_none() {
        let answer: extern "C-unwind" fn(_, _, _) -> _ = should_terminate;
        // SAFETY: The function takes and returns what AppKit declares for this method: the receiver, the selector
        // and the application, and an `NSApplicationTerminateReply`.
        unsafe { builder.add_method(question, answer) };
    }
    let order = sel!(application:openURLs:);
    if class.instance_method(order).is_none() {
        let receive: extern "C-unwind" fn(_, _, _, _) = open_urls;
        // SAFETY: The function takes and returns what AppKit declares for this method: the receiver, the selector,
        // the application and an array of `NSURL` that is never null, and nothing.
        unsafe { builder.add_method(order, receive) };
    }
    Some(builder.register())
}

/// Answers AppKit's `applicationShouldTerminate:`.
extern "C-unwind" fn should_terminate(
    _delegate: &NSObject,
    _message: Sel,
    _application: *mut AnyObject,
) -> NSApplicationTerminateReply {
    if RECEIVER
        .get()
        .is_some_and(|receiver| (receiver.ask_to_quit)())
    {
        NSApplicationTerminateReply::TerminateLater
    } else {
        NSApplicationTerminateReply::TerminateNow
    }
}

/// Receives AppKit's `application:openURLs:`. Only files count, and not addresses on the web.
extern "C-unwind" fn open_urls(
    _delegate: &NSObject,
    _message: Sel,
    _application: *mut AnyObject,
    urls: &NSArray<NSURL>,
) {
    let files = urls.iter().filter(|url| url.isFileURL());
    let paths: Vec<PathBuf> = files.filter_map(|url| url.to_file_path()).collect();
    if let Some(receiver) = RECEIVER.get()
        && !paths.is_empty()
    {
        (receiver.open)(paths);
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::path::Path;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};

    use objc2::{ClassType, msg_send};
    use objc2_foundation::NSString;

    use super::*;

    static IS_ANYONE_THERE: AtomicBool = AtomicBool::new(true);
    static OPENED: Mutex<Vec<Vec<PathBuf>>> = Mutex::new(Vec::new());

    /// Everything in one test, since a program has one delegate and connects once.
    #[test]
    fn test_connect_passes_on_what_the_delegate_receives() -> Result<(), Box<dyn Error>> {
        let class = extended_class(NSObject::class()).ok_or("the class exists already")?;
        assert!(extended_class(NSObject::class()).is_none());
        let delegate = NSObject::new();
        // SAFETY: The class is derived from `NSObject`, adds no instance variables and overrides nothing. No one
        // else has the object.
        unsafe { AnyObject::set_class(&delegate, class) };
        let application: *mut AnyObject = std::ptr::null_mut();
        let may_quit = || -> NSApplicationTerminateReply {
            // SAFETY: The object has this method, with these types.
            unsafe { msg_send![&delegate, applicationShouldTerminate: application] }
        };

        assert_eq!(may_quit(), NSApplicationTerminateReply::TerminateNow);
        connect(
            |paths| {
                if let Ok(mut opened) = OPENED.lock() {
                    opened.push(paths);
                }
            },
            || IS_ANYONE_THERE.load(Ordering::Relaxed),
        );
        assert_eq!(may_quit(), NSApplicationTerminateReply::TerminateLater);
        IS_ANYONE_THERE.store(false, Ordering::Relaxed);
        assert_eq!(may_quit(), NSApplicationTerminateReply::TerminateNow);

        let file = |path: &str| NSURL::from_file_path(path).ok_or("no address for the file");
        let web = NSURL::URLWithString(&NSString::from_str("https://example.com/c.raf"));
        let web = web.ok_or("no address on the web")?;
        let open = |urls: &NSArray<NSURL>| {
            // SAFETY: The object has this method, with these types.
            let () = unsafe { msg_send![&delegate, application: application, openURLs: urls] };
        };
        open(&NSArray::from_retained_slice(&[
            file("/photos/a b.raf")?,
            web.clone(),
            file("/photos/\u{e9}.raf")?,
        ]));
        open(&NSArray::from_retained_slice(&[web]));
        let opened = OPENED.lock().map_err(|_| "a panic elsewhere")?;
        let expected = [
            Path::new("/photos/a b.raf"),
            Path::new("/photos/\u{e9}.raf"),
        ];
        assert_eq!(*opened, [expected]);
        Ok(())
    }
}
