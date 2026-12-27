# Using Cahun

Cahun is a [digital darkroom](glossary.md#digital-darkroom): an editor for photographers who shoot
[raw](glossary.md#raw-file) and want manual control over each image. This guide describes Cahun's
controls and commands. It assumes you know the basics of photography; the [glossary](glossary.md) has a
short description of each photographic term used here, with a link to read more.

**Cahun cannot edit photographs yet.** Each feature is described here once it works.

## Installing

There is no release to download yet, so Cahun has to be built from source, on a Mac with Apple silicon:

1. Install Rust with [rustup](https://rustup.rs). If it asks for Apple's command line developer tools,
   install those too.
2. Download the source and build it:

   ```sh
   git clone https://github.com/cparo/cahun.git
   cd cahun
   cargo build --release -p cahun
   ```

## Getting started

Run Cahun from the same folder:

```sh
target/release/cahun
```

For now it prints `Cahun cannot edit photographs yet.` and exits.
