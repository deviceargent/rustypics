Get-Process rustypics -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Seconds 2
# Reinstalación forzada del producto existente
$p = Start-Process msiexec.exe -ArgumentList '/i', '"C:\Users\inmul\Projects\visor\target\wix\rustypics-0.1.0-x86_64.msi"', '/passive', '/norestart', 'REINSTALL=ALL', 'REINSTALLMODE=omus' -Wait -PassThru
Write-Output "msiexec exit: $($p.ExitCode)"
Write-Output "exe mtime: $((Get-Item 'C:\Program Files\RustyPics\rustypics.exe').LastWriteTime)"