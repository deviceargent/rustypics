Get-Process rustypics -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Seconds 2

# 1) desinstalar la version actual
$un = Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*" -ErrorAction SilentlyContinue |
    Where-Object { $_.DisplayName -like "*RustyPics*" } | Select-Object -First 1 -ExpandProperty UninstallString
Write-Output "uninstall string: $un"
if ($un) {
    # quitar comillas y /I para armar /x
    $msi = ($un -replace '[{}"]', '' -replace '/I\s*', '' -replace '/X\s*', '').Trim()
    Write-Output "msi path: $msi"
    $p = Start-Process msiexec.exe -ArgumentList '/x', "`"$msi`"", '/quiet', '/norestart' -Wait -PassThru
    Write-Output "uninstall exit: $($p.ExitCode)"
}

Start-Sleep -Seconds 2
Write-Output "exe gone: $(-not (Test-Path 'C:\Program Files\RustyPics\rustypics.exe'))"

# 2) instalar la nueva
$p2 = Start-Process msiexec.exe -ArgumentList '/i', '"C:\Users\inmul\Projects\visor\target\wix\rustypics-0.1.0-x86_64.msi"', '/quiet', '/norestart' -Wait -PassThru
Write-Output "install exit: $($p2.ExitCode)"
Write-Output "exe mtime: $((Get-Item 'C:\Program Files\RustyPics\rustypics.exe').LastWriteTime)"