# Helper script to build & run ZakiTopup Rust server cleanly on Windows
# Ensures 64-bit MinGW64 linker takes priority over legacy 32-bit Dev-C++ ld.exe
$mingw = Get-ChildItem -Path "$env:LOCALAPPDATA\Microsoft\WinGet\Packages" -Filter "x86_64-w64-mingw32-gcc.exe" -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1
if ($mingw) {
    $env:PATH = "$($mingw.DirectoryName);$env:PATH"
}
cargo run
