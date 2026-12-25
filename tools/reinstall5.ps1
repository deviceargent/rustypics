Get-Process rustypics -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Seconds 2

# desinstalar TODOS los productos RustyPics registrados
$codes = Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*" -ErrorAction SilentlyContinue |
    Where-Object { $_.DisplayName -like "*RustyPics*" } |
    ForEach-Object { ($_.UninstallString -replace '.*\{(.*)\}.*', '$1') }
Write-Output "codigos a desinstalar: $($codes -join ', ')"
foreach ($c in $codes) {
    if ($c -match '^[0-9A-Fa-f-]{36}$') {
        $p = Start-Process msiexec.exe -ArgumentList '/x', "{$c}", '/quiet', '/norestart' -Wait -PassThru
        Write-Output "uninstall {$c} exit: $($p.ExitCode)"
    }
}
Start-Sleep -Seconds 2

# limpiar el directorio residual si quedó algo
if (Test-Path 'C:\Program Files\RustyPics') {
    Remove-Item 'C:\Program Files\RustyPics' -Recurse -Force -ErrorAction SilentlyContinue
    Write-Output "directo limpio: $(-not (Test-Path 'C:\Program Files\RustyPics'))"
}

# instalación limpia de la nueva version
$p2 = Start-Process msiexec.exe -ArgumentList '/i', '"C:\Users\inmul\Projects\visor\target\wix\rustypics-0.1.0-x86_64.msi"', '/quiet', '/norestart' -Wait -PassThru
Write-Output "install exit: $($p2.ExitCode)"
Write-Output "exe mtime: $((Get-Item 'C:\Program Files\RustyPics\rustypics.exe' -ErrorAction SilentlyContinue).LastWriteTime)"

# verificar subsistema del exe instalado
$bytes = [System.IO.File]::ReadAllBytes('C:\Program Files\RustyPics\rustypics.exe')
$peOffset = [BitConverter]::ToInt32($bytes, 0x3C)
$sub = [BitConverter]::ToUInt16($bytes, $peOffset + 24 + 68)
Write-Output "subsystem instalado: $sub (2=GUI, 3=console)"