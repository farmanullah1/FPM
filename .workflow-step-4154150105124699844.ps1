          $changes = @(git status --porcelain --untracked-files=all -- contracts/golden)
          if ($LASTEXITCODE -ne 0) { throw "git status failed ($LASTEXITCODE)." }
          if ($changes.Count -gt 0) {
            $changes | ForEach-Object { Write-Host $_ }
            throw 'contracts/golden differs from a fresh C# oracle export (L36).'
          }
          Write-Host 'contracts/golden matches the fresh C# oracle export.'
