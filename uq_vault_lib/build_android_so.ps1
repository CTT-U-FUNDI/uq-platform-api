# build_android_so.ps1 — compile libuq_vault.so pour Android
# Usage : .\build_android_so.ps1 [-Targets "aarch64-linux-android armv7-linux-androideabi"]
# Prérequis : rustup target add <target>, Android NDK installe (ANDROID_NDK_HOME ou chemin par defaut)

param(
    [string[]]$Targets = @("aarch64-linux-android", "armv7-linux-androideabi", "x86_64-linux-android")
)

$ErrorActionPreference = "Stop"
$NDK = if ($env:ANDROID_NDK_HOME) { $env:ANDROID_NDK_HOME } else { "C:\Users\destin\AppData\Local\Android\Sdk\ndk\27.3.13750724" }
$BIN = "$NDK\toolchains\llvm\prebuilt\windows-x86_64\bin"
$RUSTC = "C:\Users\destin\.cargo\bin\rustc.exe"
$CARGO = "C:\Users\destin\.cargo\bin\cargo.exe"
$TARGET_DIR = "C:\Users\destin\Desktop\UQ_Platform\tmp_build\target-android"

# Le rustc du PATH (chocolatey 1.95) n'a pas le std Android —
# forcer le rustc rustup (1.99) pour toute la compilation.
$env:RUSTC = $RUSTC

$map = @{
    "aarch64-linux-android"       = @{ cc = "aarch64-linux-android30-clang.cmd"; ar = "llvm-ar.exe"; jni = "arm64-v8a" }
    "armv7-linux-androideabi"     = @{ cc = "armv7a-linux-androideabi30-clang.cmd"; ar = "llvm-ar.exe"; jni = "armeabi-v7a" }
    "x86_64-linux-android"        = @{ cc = "x86_64-linux-android30-clang.cmd";     ar = "llvm-ar.exe"; jni = "x86_64" }
}

foreach ($t in $Targets) {
    $c = $map[$t]
    if (-not $c) { Write-Host "Target inconnu: $t"; continue }
    Write-Host "=== Build $t ==="
    $envVar = "CC_" + ($t -replace '-', '_')
    $arVar = "AR_" + ($t -replace '-', '_')
    Set-Item "env:$envVar" "$BIN\$($c.cc)"
    Set-Item "env:$arVar" "$BIN\$($c.ar)"
    $env:CARGO_TARGET_DIR = $TARGET_DIR
    & $CARGO build --release --target $t --lib
    if ($LASTEXITCODE -ne 0) { Write-Host "ECHEC $t"; continue }

    $so = "C:\Users\destin\Desktop\UQ_Platform\tmp_build\target-android\$t\release\libuq_vault.so"
    $dest = "C:\Users\destin\Desktop\UQ_Platform\uq-app\modules\uq-node\android\src\main\jniLibs\$($c.jni)"
    New-Item -ItemType Directory -Force -Path $dest | Out-Null
    Copy-Item $so "$dest\libuq_vault.so" -Force
    Write-Host "OK -> $dest\libuq_vault.so"
}
