//! Adds to the application delegate, the object that macOS asks and tells things about the whole program.
//!
//! The window toolkit's library winit sets a delegate of its own when it starts, and panics if it finds another
//! in its place. So its delegate stays, and gets a class that is derived from its own and answers one question
//! more. This happens once winit has set it, and before macOS has finished starting the program.

#![allow(unsafe_code)] // The only module that may have unsafe code (ADR-0098).

use std::ptr::NonNull;
use std::sync::OnceLock;

use block2::RcBlock;
use objc2::runtime::{AnyClass, AnyObject, ClassBuilder, NSObject, Sel};
use objc2::{MainThreadMarker, sel};
use objc2_app_kit::{
    NSApplication, NSApplicationTerminateReply, NSApplicationWillFinishLaunchingNotification,
};
use objc2_foundation::{NSNotification, NSNotificationCenter};

/// Passes on the question whether the program may quit. Gives whether anyone will answer it.
type Ask = Box<dyn Fn() -> bool + Send + Sync>;

/// Who is asked whether the program may quit.
static ASK: OnceLock<Ask> = OnceLock::new();

/// From now on, macOS asks `ask` before it ends the program, and waits for [`agree_to_quit`]. If `ask` gives
/// `false`, nobody is there to answer, and the program ends at once.
///
/// Must be called on the main thread, before the window toolkit starts. Only the first call counts.
pub fn on_quit(ask: impl Fn() -> bool + Send + Sync + 'static) {
    if ASK.set(Box::new(ask)).is_err() {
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

/// Lets macOS end the program, after it asked. Does nothing when called from another thread than the main one.
pub fn agree_to_quit() {
    if let Some(main_thread) = MainThreadMarker::new() {
        NSApplication::sharedApplication(main_thread).replyToApplicationShouldTerminate(true);
    }
}

/// Makes the application delegate answer whether the program may quit. Without a delegate, or with one that
/// answers already, it changes nothing.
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
    // AppKit notes which questions a delegate answers when it is set, so it is set again. `delegate` keeps it
    // alive meanwhile.
    application.setDelegate(None);
    application.setDelegate(Some(&delegate));
}

/// A class derived from `class` that also answers whether the program may quit. `None` if `class` does already,
/// or if this was called before.
fn extended_class(class: &AnyClass) -> Option<&'static AnyClass> {
    let question = sel!(applicationShouldTerminate:);
    if class.instance_method(question).is_some() {
        return None;
    }
    let mut builder = ClassBuilder::new(c"CahunApplicationDelegate", class)?;
    let answer: extern "C-unwind" fn(_, _, _) -> _ = should_terminate;
    // SAFETY: The function takes and returns what AppKit's declaration of this method says: the receiver, the
    // selector and the application, and an `NSApplicationTerminateReply`.
    unsafe { builder.add_method(question, answer) };
    Some(builder.register())
}

/// Answers AppKit's `applicationShouldTerminate:`.
extern "C-unwind" fn should_terminate(
    _delegate: &NSObject,
    _question: Sel,
    _application: *mut AnyObject,
) -> NSApplicationTerminateReply {
    if ASK.get().is_some_and(|ask| ask()) {
        NSApplicationTerminateReply::TerminateLater
    } else {
        NSApplicationTerminateReply::TerminateNow
    }
}
