param(
    [string]$OutPath = "docs/images/social-preview.png"
)

# Card V9-27: the GitHub social preview (1280x640) is composed from FPM's own emblem and text.
# No stock art, no generated imagery, no Microsoft assets.

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSCommandPath)
Add-Type -AssemblyName System.Drawing

$logoPath = Join-Path $repoRoot 'docs/images/logo.png'
if (-not (Test-Path $logoPath)) { throw "Missing $logoPath" }

$out = if ([System.IO.Path]::IsPathRooted($OutPath)) { $OutPath } else { Join-Path $repoRoot $OutPath }
$width = 1280
$height = 640

$bitmap = New-Object System.Drawing.Bitmap($width, $height)
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
$graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$graphics.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::ClearTypeGridFit

try {
    $background = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(15, 17, 21))
    $graphics.FillRectangle($background, 0, 0, $width, $height)

    # Gold accent bar, the same colour family as the emblem.
    $accent = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(240, 180, 41))
    $graphics.FillRectangle($accent, 0, 0, 12, $height)

    $logo = [System.Drawing.Image]::FromFile($logoPath)
    try {
        $logoSize = 260
        $graphics.DrawImage($logo, 96, [int](($height - $logoSize) / 2), $logoSize, $logoSize)
    }
    finally {
        $logo.Dispose()
    }

    $titleFont = New-Object System.Drawing.Font('Segoe UI', 92, [System.Drawing.FontStyle]::Bold)
    $subtitleFont = New-Object System.Drawing.Font('Segoe UI', 34, [System.Drawing.FontStyle]::Regular)
    $taglineFont = New-Object System.Drawing.Font('Segoe UI', 24, [System.Drawing.FontStyle]::Regular)
    $white = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(245, 245, 245))
    $muted = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(170, 176, 186))

    $graphics.DrawString('FPM', $titleFont, $white, 400, 196)
    $graphics.DrawString('Farmanullah PC Manager', $subtitleFont, $white, 408, 336)
    $graphics.DrawString('Cleanup, boost, storage, protection and opt-in debloat.', $taglineFont, $muted, 408, 406)
    $graphics.DrawString('Local-first. No telemetry. GPL-3.0.', $taglineFont, $muted, 408, 446)

    $directory = Split-Path -Parent $out
    if ($directory) { New-Item -ItemType Directory -Force $directory | Out-Null }
    $bitmap.Save($out, [System.Drawing.Imaging.ImageFormat]::Png)
    Write-Host "Wrote $out ($width x $height)"
}
finally {
    $graphics.Dispose()
    $bitmap.Dispose()
}
