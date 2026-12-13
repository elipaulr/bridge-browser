# Run Bridge 0.4

## Recommended first run

Download the compact executable ZIP for your platform. Extract the entire archive
before opening the executable. On Windows, launch Bridge/bridge-browser.exe; on
Linux, launch Bridge/bridge-browser. Do not launch directly from inside the ZIP.
The fonts, artwork, welcome page, security page and fixed trusted JavaScript demo
are embedded in the executable. No browser engine or separate JavaScript runtime
installation is needed.

The welcome page recommends trusted content first, then the interactive counter
demo and security review. Scroll down to open Security and limitations. The
offline security page is also available as bridge:security. Home returns to the
welcome page; the arrows control session history; F5 reloads. Ctrl+L selects the
address, Enter navigates and Escape restores the loaded address.

Website scripts are disabled by default. The trusted built-in demo does not enable
scripts on websites. Only test trusted pages; this is not suitable for email,
banking, sign-in or arbitrary modern websites. No sandbox or full compatibility
is promised. Read SECURITY.md and SECURITY-CONFIGURATION.md first.

## Platform prerequisites

Windows: x64 Windows 11 is the initial target. The distributed executable is an
unsigned MinGW cross-build with OS DLL dependencies. It has not been run on
Windows 11 in this environment. There is no signed installer, updater or Windows
runtime-certification claim.

Linux: x64 Linux with glibc 2.34+, libgcc_s, an X11 desktop and libX11/libXcursor.
The native window is tested in the development environment, not every Linux
distribution. A pure Wayland session needs XWayland support. Required OS libraries
are not included in the portable ZIP.

The 100 MB+ full offline kit is for development/rebuilding, not needed to try the
compact executable. It contains actual locked dependency sources, both binaries
and source/documentation. Rust/Cargo, target standard libraries, system compilers
and OS dependencies are prerequisites, not bundled. See OFFLINE-KIT.md.

## Startup and navigation failures

Unsupported/missing document MIME, invalid certificates, unsupported URLs and
resource limits may reject a page. There is no unsafe certificate bypass. Use
the navigation error message and security guidance rather than disabling guards.
If a native window cannot start, the executable reports a platform/window failure;
this is not proof that the downloaded package is compatible with the OS.

Archive manifests identify the exact merged source commit and executable SHA-256.
The release supplies checksums for all archives. Hash verification detects an
artifact mismatch, not malware or trustworthiness. No production-security or
perfect-browsing guarantee follows from successful startup.
