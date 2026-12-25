Set-Location C:\Users\inmul\Projects\visor
git add -A
git -c user.name="deviceargent" -c user.email="deviceargent@users.noreply.github.com" commit -F .git\COMMIT_MSG_TMP
Write-Output "COMMIT_EXIT=$LASTEXITCODE"
git push origin main
Write-Output "PUSH_EXIT=$LASTEXITCODE"
git log --oneline | Select-Object -First 2