Get-Process rustypics -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Seconds 2

$p = Start-Process msiexec.exe -ArgumentList '/x', '{076092AB-38C4-41C7-8BF2-E2AA26EEBFDB}', '/quiet', '/norestart' -Wait -PassThru
Write-Output "uninstall exit: $($p.ExitCode)"
Start-Sleep -Seconds 2
Write-Output "exe gone: $(-not (Test-Path 'C:\Program Files\RustyPics\rustypics.exe'))"

$p2 = Start-Process msiexec.exe -ArgumentList '/i', '"C:\Users\inmul\Projects\visor\target\wix\rustypics-0.1.0-x86_64.msi"', '/quiet', '/norestart' -Wait -PassThru
Write-Output "install exit: $($p2.ExitCode)"
Write-Output "exe mtime: $((Get-Item 'C:\Program Files\RustyPics\rustypics.exe').LastWriteTime)"