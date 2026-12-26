$ErrorActionPreference = "Stop"
Set-Location C:\Users\inmul\Projects\visor

Write-Output "== creating repo =="
gh repo create rustypics --public --source . --remote origin --push --description "Native ultra-lightweight image viewer for Windows. Rust + egui, ~8 MB, no Electron. EVA-inspired amber UI." 2>&1

Write-Output "== topics =="
gh repo edit rustypics --add-topic rust --add-topic egui --add-topic image-viewer --add-topic windows --add-topic lightweight --add-topic file-explorer --add-topic gui --add-topic rustlang 2>&1

Write-Output "== release =="
gh release create v0.1.0 target\wix\rustypics-0.1.0-x86_64.msi --title "RustyPics v0.1.0" --notes-file tools\release_notes.md 2>&1

Write-Output "DONE=$LASTEXITCODE"