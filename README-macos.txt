Mechvibes for macOS
===================

This fork is based on Mechvibes v0.8.2. It bundles EG Oreo for the keyboard
and Wooden for the mouse. Each row has its own volume slider and mute button.
M and Control+Option+M play normal key sounds. There is no global mute shortcut
or menu bar icon.

Click the eye button to hide the window and its Dock icon. Open Mechvibes
again in Finder or Spotlight to show it. Click the X to quit. The --minimized
argument starts the app in the background.

Build from this branch on a Mac with Rust and Xcode command line tools

    cargo build --locked --release --no-default-features --features desktop
    APP_ONLY=1 bash scripts/build-macos-app.sh 0.8.2

The resulting dist/Mechvibes.app is locally signed and not notarized.
Omit APP_ONLY=1 to package a disk image instead.

The app uses a listen-only event tap to play sounds for key presses and
mouse clicks. If prompted, review Mechvibes in System Settings > Privacy &
Security > Input Monitoring. After changing permission, quit and reopen
the app. Preferences live in ~/Library/Application Support/Mechvibes.
