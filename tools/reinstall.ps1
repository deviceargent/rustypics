Get-Process rustypics -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Seconds 1
msiexec /i "C:\Users\inmul\Projects\visor\target\wix\rustypics-0.1.0-x86_64.msi" /quiet /norestart
Write-Output "msiexec exit: $LASTEXITCODE"
Write-Output "exe exists: $(Test-Path 'C:\Program Files\RustyPics\rustypics.exe')"
Write-Output "exe mtime: $((Get-Item 'C:\Program Files\RustyPics\rustypics.exe').LastWriteTime)"