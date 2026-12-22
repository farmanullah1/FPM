          $goldenRoot = (Resolve-Path (Join-Path $env:GITHUB_WORKSPACE 'contracts/golden')).Path.TrimEnd([System.IO.Path]::DirectorySeparatorChar)
          $oracle = Join-Path $env:GITHUB_WORKSPACE 'golden-oracle'
          if (-not (Test-Path (Join-Path $oracle 'fpm-core'))) {
            $nested = Join-Path $oracle 'contracts/golden'
            if (Test-Path (Join-Path $nested 'fpm-core')) { $oracle = $nested }
            else { throw 'The golden-vectors artifact does not contain fpm-core/*.json.' }
          }
          $oracleRoot = (Resolve-Path $oracle).Path.TrimEnd([System.IO.Path]::DirectorySeparatorChar)
          $oracleFiles = @(Get-ChildItem -Path $oracleRoot -Recurse -Filter *.json -File)
          if ($oracleFiles.Count -eq 0) { throw 'The golden-vectors artifact contains no *.json vectors.' }
          $differences = @()
          foreach ($file in $oracleFiles) {
            $relative = $file.FullName.Substring($oracleRoot.Length + 1)
            $committed = Join-Path $goldenRoot $relative
            if (-not (Test-Path -LiteralPath $committed -PathType Leaf)) {
              $differences += "only in the C# oracle artifact: $relative"
              continue
            }
            $oracleHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $file.FullName).Hash
            $committedHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $committed).Hash
            if ($oracleHash -ne $committedHash) { $differences += "differs from the C# oracle: $relative" }
          }
          foreach ($file in @(Get-ChildItem -Path $goldenRoot -Recurse -Filter *.json -File)) {
            $relative = $file.FullName.Substring($goldenRoot.Length + 1)
            if (-not (Test-Path -LiteralPath (Join-Path $oracleRoot $relative) -PathType Leaf)) {
              $differences += "not exported by the C# oracle: $relative"
            }
          }
          if ($differences.Count -gt 0) {
            $differences | ForEach-Object { Write-Host $_ }
            throw 'Golden vectors differ between the C# oracle and contracts/golden (L36).'
          }
          Write-Host "C# oracle vectors match contracts/golden ($($oracleFiles.Count) JSON files)."
