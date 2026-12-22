          $goldenRoot = (Resolve-Path (Join-Path $env:GITHUB_WORKSPACE 'contracts/golden')).Path.TrimEnd([System.IO.Path]::DirectorySeparatorChar)
          $oracle = Join-Path $env:GITHUB_WORKSPACE 'golden-oracle'
          if (-not (Test-Path (Join-Path $oracle 'fpm-core'))) {
            $nested = Join-Path $oracle 'contracts/golden'
            if (Test-Path (Join-Path $nested 'fpm-core')) { $oracle = $nested }
            else { throw 'The golden-vectors artifact does not contain fpm-core/*.json.' }
          }
          $oracleRoot = (Resolve-Path $oracle).Path.TrimEnd([System.IO.Path]::DirectorySeparatorChar)
          foreach ($file in @(Get-ChildItem -Path $oracleRoot -Recurse -Filter *.json -File)) {
            $relative = $file.FullName.Substring($oracleRoot.Length + 1)
            $destination = Join-Path $goldenRoot $relative
            New-Item -ItemType Directory -Path (Split-Path -Parent $destination) -Force | Out-Null
            Copy-Item -LiteralPath $file.FullName -Destination $destination -Force
          }
          cargo test -p fpm-golden --locked
          if ($LASTEXITCODE -ne 0) { throw "fpm-golden failed ($LASTEXITCODE)." }
