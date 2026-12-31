# Local handler check

With Rust installed, run from the repository root. Use an output directory outside the source tree.

Linux

~~~sh
rustc --edition 2021 examples/managed-native/main.rs -o "${TMPDIR:-/tmp}/text-size"
"${TMPDIR:-/tmp}/text-size" "abc中"
~~~

Windows PowerShell 7

~~~powershell
rustc --edition 2021 examples/managed-native/main.rs -o "$env:TEMP/text-size.exe"
& "$env:TEMP/text-size.exe" "abc中"
~~~

Expected output is {"bytes":6}. Missing input, multiple arguments or more than 1024 Unicode scalar values return a failure exit code. The CLI takes the value of the input schema’s text property directly. It does not implement stdio-framed-jsonrpc-v1, start a sandbox or require a GitHub release, certificate or signature.
