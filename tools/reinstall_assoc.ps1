Get-Process rustypics -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Seconds 2

# 1) quitar la asociacion vieja (ProgIDs RustyPics.* y Applications\rustypics.exe)
foreach ($ext in @("png","jpg","jpeg","gif","webp","bmp","ico","tif","tiff")) {
    reg delete "HKCR\RustyPics.$ext" /f 2>$null | Out-Null
}
reg delete "HKCR\Applications\rustypics.exe" /f 2>$null | Out-Null
Write-Output "vieja limpia: $(-not (Test-Path 'HKCR:\RustyPics.png'))"

# 2) desinstalar productos RustyPics registrados
$codes = Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*" -ErrorAction SilentlyContinue |
    Where-Object { $_.DisplayName -like "*RustyPics*" } |
    ForEach-Object { ($_.UninstallString -replace '.*\{(.*)\}.*', '$1') }
foreach ($c in $codes) {
    if ($c -match '^[0-9A-Fa-f-]{36}$') {
        $p = Start-Process msiexec.exe -ArgumentList '/x', "{$c}", '/quiet', '/norestart' -Wait -PassThru
        Write-Output "uninstall {$c} exit: $($p.ExitCode)"
    }
}
Start-Sleep -Seconds 2
if (Test-Path 'C:\Program Files\RustyPics') {
    Remove-Item 'C:\Program Files\RustyPics' -Recurse -Force -ErrorAction SilentlyContinue
}

# 3) instalar la nueva version (con asociaciones)
$p2 = Start-Process msiexec.exe -ArgumentList '/i', '"C:\Users\inmul\Projects\visor\target\wix\rustypics-0.1.0-x86_64.msi"', '/quiet', '/norestart' -Wait -PassThru
Write-Output "install exit: $($p2.ExitCode)"
Write-Output "exe mtime: $((Get-Item 'C:\Program Files\RustyPics\rustypics.exe' -ErrorAction SilentlyContinue).LastWriteTime)"

# 4) verificar el registro
Write-Output "=== .png ==="; reg query "HKCR\.png" 2>$null
Write-Output "=== RustyPics.png ==="; reg query "HKCR\RustyPics.png" /s 2>$null
Write-Output "=== Applications ==="; reg query "HKCR\Applications\rustypics.exe" /s 2>$null