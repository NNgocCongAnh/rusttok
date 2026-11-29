$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$sdk = "D:\Android\Sdk"
$buildTools = "$sdk\build-tools\35.0.0"
$platformJar = "$sdk\platforms\android-33\android.jar"
$ndkBin = "$sdk\ndk\26.3.11579264\toolchains\llvm\prebuilt\windows-x86_64\bin"

$outDir = "$root\build"
if (Test-Path $outDir) { Remove-Item -Recurse -Force $outDir }
New-Item -ItemType Directory -Force -Path "$outDir\classes", "$outDir\dex", "$outDir\res_compiled", "$outDir\lib\armeabi-v7a" | Out-Null

Write-Host "[1/5] Building Rust native library (armv7-linux-androideabi)..."
$env:CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER = "$ndkBin\clang.exe"
$env:RUSTFLAGS = "-C link-arg=--target=armv7a-linux-androideabi26"
$env:CC_armv7_linux_androideabi = "$ndkBin\clang.exe"
$env:AR_armv7_linux_androideabi = "$ndkBin\llvm-ar.exe"

Push-Location "$root\rust"
cargo build --release --target armv7-linux-androideabi
if ($LASTEXITCODE -ne 0) { Pop-Location; exit 1 }
Pop-Location

Copy-Item "$root\rust\target\armv7-linux-androideabi\release\librusttok.so" "$outDir\lib\armeabi-v7a\librusttok.so" -Force

Write-Host "[2/5] Compiling resources with aapt2..."
& "$buildTools\aapt2.exe" compile --dir "$root\android\res" -o "$outDir\res_compiled\res.zip"
if ($LASTEXITCODE -ne 0) { exit 1 }

& "$buildTools\aapt2.exe" link -o "$outDir\unaligned.apk" `
    -I $platformJar `
    --manifest "$root\android\AndroidManifest.xml" `
    --auto-add-overlay `
    -R "$outDir\res_compiled\res.zip" `
    --min-sdk-version 26 --target-sdk-version 33
if ($LASTEXITCODE -ne 0) { exit 1 }

Write-Host "[3/5] Compiling Java + DEX..."
javac --release 11 -classpath $platformJar -d "$outDir\classes" `
    "$root\android\src\com\n3on\rusttok\RustBridge.java" `
    "$root\android\src\com\n3on\rusttok\MainActivity.java"
if ($LASTEXITCODE -ne 0) { exit 1 }

$classFiles = Get-ChildItem "$outDir\classes" -Recurse -Filter "*.class" | ForEach-Object { $_.FullName }
java -cp "$buildTools\lib\d8.jar" com.android.tools.r8.D8 --release --min-api 26 --lib $platformJar --output "$outDir\dex" @classFiles
if ($LASTEXITCODE -ne 0) { exit 1 }

Write-Host "[4/5] Packing classes.dex and librusttok.so into APK..."
python -c @"
import zipfile, os
with zipfile.ZipFile(r'$outDir\unaligned.apk', 'a') as z:
    z.write(r'$outDir\dex\classes.dex', 'classes.dex', compress_type=zipfile.ZIP_DEFLATED)
    z.write(r'$outDir\lib\armeabi-v7a\librusttok.so', 'lib/armeabi-v7a/librusttok.so', compress_type=zipfile.ZIP_STORED)
"@
if ($LASTEXITCODE -ne 0) { exit 1 }

Write-Host "[5/5] Aligning and signing APK..."
& "$buildTools\zipalign.exe" -p -f 4 "$outDir\unaligned.apk" "$outDir\aligned.apk"
if ($LASTEXITCODE -ne 0) { exit 1 }

$keystore = "$root\debug.keystore"
if (!(Test-Path $keystore)) {
    keytool -genkey -v -keystore $keystore -storepass android -alias androiddebugkey -keypass android -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=RustTok,O=N3ON,C=VN"
    if ($LASTEXITCODE -ne 0) { exit 1 }
}

$apkOut = "$root\rusttok.apk"
java -jar "$buildTools\lib\apksigner.jar" sign --ks $keystore --ks-pass pass:android --key-pass pass:android --out $apkOut "$outDir\aligned.apk"
if ($LASTEXITCODE -ne 0) { exit 1 }

$sizeMB = [math]::Round((Get-Item $apkOut).Length / 1MB, 2)
Write-Host "DONE: $apkOut ($sizeMB MB)"
