# Downloads a pinned cargo-deny from its own releases, checks its SHA-256 and
# puts it on PATH for later steps. Change the version and the hash together.
$ErrorActionPreference = 'Stop'
$folder = 'cargo-deny-0.22.3-x86_64-pc-windows-msvc'
$url = "https://github.com/EmbarkStudios/cargo-deny/releases/download/0.22.3/$folder.tar.gz"
$sha256 = '244ce1116e926a0c16dec32fffcaac92f6580c14768c8609c3be6861291d724c'
$archive = Join-Path $env:RUNNER_TEMP 'cargo-deny.tar.gz'
Invoke-WebRequest -Uri $url -OutFile $archive
$hash = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash
if ($hash -ne $sha256) { throw "cargo-deny has the wrong SHA-256: $hash" }
& "$env:SystemRoot\System32\tar.exe" -xf $archive -C $env:RUNNER_TEMP
if ($LASTEXITCODE -ne 0) { throw 'could not unpack cargo-deny' }
Join-Path $env:RUNNER_TEMP $folder | Add-Content -LiteralPath $env:GITHUB_PATH
