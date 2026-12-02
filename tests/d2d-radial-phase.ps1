param([string]$ExecutorsPath = 'exe')

$ErrorActionPreference = 'Stop'

function Get-StepStops($colors) {
    # Duplicate internal stops so each of the four texels has a known color.
    return "8 0 $($colors[0] -join ' ') 255 0.33333334 $($colors[0] -join ' ') 255" +
        " 0.33333334 $($colors[1] -join ' ') 255 0.6666667 $($colors[1] -join ' ') 255" +
        " 0.6666667 $($colors[2] -join ' ') 255 1 $($colors[2] -join ' ') 255" +
        " 1 $($colors[3] -join ' ') 255 2 $($colors[3] -join ' ') 255"
}

function Format-RadialSample($colors, [int]$position) {
    $texel = $position -shr 8
    $weight = $position -band 255
    $left = $colors[$texel]
    $right = $colors[[Math]::Min(3, $texel + 1)]
    $pixel = foreach ($channel in 2, 1, 0) {
        $weighted = $left[$channel] * (256 - $weight) + $right[$channel] * $weight
        ($weighted -shr 8).ToString('x2')
    }
    return ($pixel -join '') + 'ff'
}

# With both step palettes, every 24.8 position from the first to the last texel center
# has a unique pixel pair. The two-stop ramp checks that the same weight predicts its color.
$primary = @(@(255, 0, 0), @(0, 255, 0), @(0, 0, 255), @(255, 0, 0))
$cumulative = @(@(0, 0, 0), @(255, 0, 0), @(255, 255, 0), @(255, 255, 255))
$palettes = @(
    @{ Name = 'primary'; Stops = (Get-StepStops $primary); Colors = $primary }
    @{ Name = 'cumulative'; Stops = (Get-StepStops $cumulative); Colors = $cumulative }
    @{ Name = 'ramp'; Stops = '2 0 0 0 0 255 1 0 255 255 255'; Colors = @(@(0, 43, 43), @(0, 128, 128), @(0, 213, 213), @(0, 255, 255)) }
)

$cases = [Collections.Generic.List[object]]::new()
$inputLines = [Collections.Generic.List[string]]::new()
$recordings = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'fixtures/d2d_radial_phase.txt') |
    Where-Object { $_ -and !$_.StartsWith('#') }
foreach ($line in $recordings) {
    $parameter, $shift, $steps, $positions = $line -split ' '
    $translation = [int]$shift
    $value = [BitConverter]::Int32BitsToSingle(0x40400000 + [int]$steps)
    $decimal = $value.ToString('R', [Globalization.CultureInfo]::InvariantCulture)
    $center = '3'
    $radius = '3'
    if ($parameter -eq 'center') { $center = $decimal } else { $radius = $decimal }
    foreach ($axis in 'x', 'y') {
        if ($axis -eq 'x') {
            $transform = "1 0 0 1 $translation 0"
            $ellipse = "$center 2.5 0 0 $radius 3.5"
        } else {
            $transform = "1 0 0 1 0 $translation"
            $ellipse = "2.5 $center 0 0 3.5 $radius"
        }
        foreach ($palette in $palettes) {
            $name = "axial-$axis-$parameter-$shift-$steps-$($palette.Name)"
            $inputLines.AddRange([string[]]@("case $name", 'd2target 20 20', 'd2clear 0 0 0 0', 'd2aa aliased',
                "d2xform $transform", "d2grad -20 -20 30 30 rad 22 clamp $ellipse $($palette.Stops)",
                'd2read', 'end'))
            $expected = foreach ($position in $positions) { Format-RadialSample $palette.Colors $position }
            $cases.Add(@{ Name = $name; Axis = $axis; Translation = $translation; Pixels = $expected -join ' ' })
        }
    }
}
if ($cases.Count -eq 0) { throw 'No Direct2D radial inputs' }

$inputFile = New-TemporaryFile
try {
    [IO.File]::WriteAllLines($inputFile.FullName, $inputLines)
    foreach ($arch in 32, 64) {
        $executor = (Resolve-Path -LiteralPath (Join-Path $ExecutorsPath "kikizake_d2dgradientmap-$arch.exe")).Path
        $output = & $executor $inputFile.FullName
        if ($LASTEXITCODE -ne 0 -or $output[0] -cne 'kikizake d2dgradientmap' -or
            $output.Count -ne (2 + 24 * $cases.Count) -or $output[-1] -cne 'done') {
            throw "Direct2D x$arch did not return every case"
        }
        $index = 1
        foreach ($case in $cases) {
            if ($output[$index] -cne "case $($case.Name)" -or $output[$index + 1] -cne 'target 00000000' -or
                $output[$index + 2] -cne 'end 00000000' -or $output[$index + 3] -cne 'px 0 20 20 32') {
                throw "Direct2D x$arch returned an invalid frame for $($case.Name)"
            }
            $pixels = $index + 4
            $actual = foreach ($offset in 0..5) {
                $along = $case.Translation + $offset
                if ($case.Axis -eq 'x') { $x, $y = $along, 2 } else { $x, $y = 2, $along }
                $output[$pixels + $y].Substring(8 * $x, 8)
            }
            if (($actual -join ' ') -cne $case.Pixels) {
                throw "Direct2D x$arch $($case.Name) expected $($case.Pixels), got $actual"
            }
            $index += 24
        }
        Write-Output "Direct2D x$arch matched radial sampling in all $($cases.Count) cases"
    }
} finally {
    Remove-Item -LiteralPath $inputFile.FullName
}
