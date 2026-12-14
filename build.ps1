$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    docker buildx build --target artifact --output 'type=local,dest=dist' .
    if ($LASTEXITCODE -ne 0) { throw "Docker build failed (exit $LASTEXITCODE)." }
    $artifact = Get-Item -LiteralPath './dist/Matrix.scr'
    if ($artifact.Length -eq 0) { throw 'Matrix.scr is empty.' }
    Write-Output "Built $($artifact.FullName)"
} finally {
    Pop-Location
}
