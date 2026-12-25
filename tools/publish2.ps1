$ErrorActionPreference = "Continue"
Set-Location C:\Users\inmul\Projects\visor

Write-Output "== topics =="
gh repo edit rustypics --add-topic rust --add-topic egui --add-topic image-viewer --add-topic windows --add-topic lightweight --add-topic file-explorer --add-topic gui 2>&1 | Out-String

Write-Output "== release =="
gh release create v0.1.0 target\wix\rustypics-0.1.0-x86_64.msi --title "RustyPics v0.1.0" --notes-file tools\release_notes.md 2>&1 | Out-String

Write-Output "== verify =="
gh repo view deviceargent/rustypics --json url,visibility,repositoryTopics --jq '{url: .url, visibility: .visibility, topics: [.repositoryTopics[].name]}' 2>&1 | Out-String
gh release view v0.1.0 --json tagName,assets --jq '{tag: .tagName, assets: [.assets[].name]}' 2>&1 | Out-String
Write-Output "SCRIPT_DONE"