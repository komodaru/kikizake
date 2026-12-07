param(
    [string]$ExecutorsPath = 'exe',
    [string]$ModelPath,
    [switch]$WrapSeam,
    [switch]$MirrorFocus,
    [switch]$CenteredTransform
)

$ErrorActionPreference = 'Stop'
$model = if ($ModelPath) { (Resolve-Path -LiteralPath $ModelPath).Path }
$runner = if ($model) { 'model' } else { 'Windows' }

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
$phases = [Collections.Generic.HashSet[string]]::new()
$fixture = if ($CenteredTransform) {
    'fixtures/d2d_radial_centered_transform.txt'
} elseif ($MirrorFocus) {
    'fixtures/d2d_radial_mirror_focus.txt'
} elseif ($WrapSeam) {
    'fixtures/d2d_radial_wrap.txt'
} else {
    'fixtures/d2d_radial_phase.txt'
}
$recordings = Get-Content -LiteralPath (Join-Path $PSScriptRoot $fixture) |
    Where-Object { $_ -and !$_.StartsWith('#') }
foreach ($line in $recordings) {
    if ($CenteredTransform) {
        $boundary = $null
        if ($line.StartsWith('step ')) {
            $null, $boundary, $line = $line -split '\s+', 3
        }
        $a, $b, $c, $d, $tx, $ty, $row, $column, $pixels = $line -split '\s+'
        $stops = '2 0 255 0 0 255 1 0 255 0 255'
        if ($boundary) {
            if ($boundary -cnotmatch '^(0\.[0-9]+|1)$' -or $pixels.Count -ne 6 -or
                ($pixels | Where-Object { $_ -cnotmatch '^\d{1,3}$' -or [int]$_ -gt 256 })) {
                throw "Invalid centered radial step recording $boundary $line"
            }
            $stops = "4 0 255 0 0 255 $boundary 255 0 0 255 $boundary 0 255 0 255 1 0 255 0 255"
            $stepColors = @(@(255, 0, 0), @(0, 255, 0), @(0, 255, 0), @(0, 255, 0))
            $pixels = foreach ($weight in $pixels) { Format-RadialSample $stepColors $weight }
        }
        if ($row -cnotmatch '^([0-9]|1[0-9])$' -or $column -cnotmatch '^([0-9]|1[0-4])$' -or
            $pixels.Count -ne 6 -or
            ($pixels | Where-Object { $_ -cnotmatch '^[0-9a-f]{8}$' })) {
            throw "Invalid centered radial recording $line"
        }
        $matrix = "$a $b $c $d $tx $ty"
        if (!$phases.Add("$boundary/$matrix/$row/$column")) { throw "Duplicate centered radial recording $line" }
        $gradient = "d2grad -128 -128 128 128 rad 22 clamp 1 1 0 0 2 1 $stops"
        foreach ($placement in 'target', 'brush') {
            $name = "centered-$($cases.Count)-$placement"
            $inputLines.AddRange([string[]]@("case $name", 'd2target 20 20', 'd2aa aliased'))
            if ($placement -ceq 'target') {
                $inputLines.Add("d2xform $matrix")
                $inputLines.Add($gradient)
            } else {
                $inputLines.Add("$gradient 1 $matrix")
            }
            $inputLines.AddRange([string[]]@('d2read', 'end'))
            $cases.Add(@{ Name = $name; Axis = 'x'; Along = [int]$column; Across = [int]$row; Pixels = $pixels -join ' ' })
        }
        continue
    }
    if ($MirrorFocus) {
        $gamma, $opacity, $pixels = $line -split '\s+'
        if ($gamma -cnotin '10', '22' -or $opacity -cnotin '1', '0.625', '0.84375', '0.91' -or
            $pixels.Count -ne 6 -or ($pixels | Where-Object { $_ -cnotmatch '^[0-9a-f]{8}$' })) {
            throw "Invalid Direct2D mirror focus recording $line"
        }
        $name = "mirror-focus-$gamma-$opacity"
        if (!$phases.Add($name)) { throw "Duplicate radial mirror focus recording $line" }
        $stops = '4 0 90 15 240 0 0.125 100 63 80 165 0.625 220 101 81 188 1 222 190 12 249'
        $ellipse = '-4.75 -6.5 1.53125 4.40625 -8.8125 4.5625'
        $brush = '1.25 .125 -.25 .75 .5 .25'
        $inputLines.AddRange([string[]]@("case $name", 'd2target 20 20', 'd2aa aliased', 'd2clear 0 0 0 0',
            'd2xform 1 .25 -.375 1 .125 -.75', "d2grad -64 -64 64 64 rad $gamma mirror $ellipse $stops $opacity $brush",
            'd2read', 'end'))
        $cases.Add(@{ Name = $name; Axis = 'x'; Along = 0; Across = 4; Pixels = $pixels -join ' ' })
        continue
    }
    if ($WrapSeam) {
        $orientation, $radius, $focusX, $focusY, $weights = $line -split '\s+'
        if ($radius -cnotmatch '^\d+(\.\d+)?$' -or $focusX -cnotin '-0.125', '0.125' -or
            $focusY -cnotin '-0.25', '0.25' -or $weights.Count -ne 6 -or
            ($weights | Where-Object { $_ -cnotmatch '^\d{1,3}$' -or [int]$_ -lt 1 -or [int]$_ -gt 255 })) {
            throw "Invalid radial wrap recording $line"
        }
        $axis = 'x'
        # The focus reaches two periods on each side at local y = 0.5 or 3.5.
        # Each transform places that line on a device row or column.
        $across = if ($focusY -eq '-0.25') { 0 } else { 3 }
        $transform = switch -CaseSensitive ($orientation) {
            'identity' { '1 0 0 1 0 0' }
            'quarter-turn' {
                $axis = 'y'
                $across = 7 - $across
                '0 1 -1 0 8 0'
            }
            'reflect-y' {
                $across = 7 - $across
                '1 0 0 -1 0 8'
            }
            default { throw "Invalid radial wrap transform $orientation" }
        }
        $name = "wrap-seam-$orientation-$radius-$focusX-$focusY"
        if (!$phases.Add($name)) { throw "Duplicate radial wrap recording $line" }
        # Red and green plateaus keep the last and first texels fixed as the ramp size changes.
        $stops = '4 0 0 255 0 255 0.25 0 255 0 255 0.75 255 0 0 255 1 255 0 0 255'
        $inputLines.AddRange([string[]]@("case $name", 'd2target 20 20', 'd2clear 0 0 0 0', 'd2aa aliased',
            "d2xform $transform", "d2grad -20 -20 30 30 rad 10 wrap 3 2 $focusX $focusY $radius 0.875 $stops",
            'd2read', 'end'))
        $expected = foreach ($weight in $weights) {
            # Interpolation floors each channel. In the open interval this palette encodes the weight.
            '00{0:x2}{1:x2}ff' -f ([int]$weight - 1), (255 - [int]$weight)
        }
        $cases.Add(@{ Name = $name; Axis = $axis; Along = 0; Across = $across; Pixels = $expected -join ' ' })
        continue
    }
    $parameter, $shift, $steps, $positions = $line -split '\s+'
    $translation = [int]$shift
    $delta = [int]$steps
    if ($parameter -cnotin 'center', 'radius' -or $translation -lt 0 -or $translation -gt 14 -or
        $positions.Count -ne 6 -or ($positions | Where-Object { [int]$_ -lt 0 -or [int]$_ -gt 768 })) {
        throw "Invalid radial phase recording $line"
    }
    if (!$phases.Add("$parameter/$translation/$delta")) { throw "Duplicate radial phase recording $line" }
    $value = [BitConverter]::Int32BitsToSingle(0x40400000 + $delta)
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
            $cases.Add(@{ Name = $name; Axis = $axis; Along = $translation; Across = 2; Pixels = $expected -join ' ' })
        }
    }
}
if ($cases.Count -eq 0) { throw 'No Direct2D radial inputs' }

$inputFile = New-TemporaryFile
$previousArch = $env:KIKIZAKE_ARCH
$previousFitted = $env:KIKIZAKE_FITTED
$totalDifferences = 0
try {
    [IO.File]::WriteAllLines($inputFile.FullName, $inputLines)
    foreach ($arch in 32, 64) {
        if ($model) {
            $env:KIKIZAKE_ARCH = [string]$arch
            $env:KIKIZAKE_FITTED = '0'
            $output = & $model model d2dgradientmap $inputFile.FullName
        } else {
            $executor = (Resolve-Path -LiteralPath (Join-Path $ExecutorsPath "kikizake_d2dgradientmap-$arch.exe")).Path
            $output = & $executor $inputFile.FullName
        }
        if ($LASTEXITCODE -ne 0 -or $output[0] -cne 'kikizake d2dgradientmap' -or
            $output.Count -ne (2 + 24 * $cases.Count) -or $output[-1] -cne 'done') {
            throw "Direct2D $runner x$arch did not return every case"
        }
        $index = 1
        $differences = 0
        $firstDifference = $null
        foreach ($case in $cases) {
            if ($output[$index] -cne "case $($case.Name)" -or $output[$index + 1] -cne 'target 00000000' -or
                $output[$index + 2] -cne 'end 00000000' -or $output[$index + 3] -cne 'px 0 20 20 32') {
                throw "Direct2D $runner x$arch returned an invalid frame for $($case.Name)"
            }
            $pixels = $index + 4
            $actual = foreach ($offset in 0..5) {
                $along = $case.Along + $offset
                if ($case.Axis -eq 'x') { $x, $y = $along, $case.Across } else { $x, $y = $case.Across, $along }
                $output[$pixels + $y].Substring(8 * $x, 8)
            }
            if (($actual -join ' ') -cne $case.Pixels) {
                $detail = "Direct2D $runner x$arch $($case.Name) expected $($case.Pixels), got $actual"
                if (!$model) { throw $detail }
                $differences++
                if (!$firstDifference) { $firstDifference = $detail }
            }
            $index += 24
        }
        if ($differences) {
            Write-Output "Direct2D $runner x$arch differs in $differences of $($cases.Count) radial cases"
            Write-Output $firstDifference
            $totalDifferences += $differences
        } else {
            Write-Output "Direct2D $runner x$arch matched radial sampling in all $($cases.Count) cases"
        }
    }
    if ($totalDifferences) { throw "Direct2D model differs in $totalDifferences radial cases across x86 and x64" }
} finally {
    if ($model) {
        $env:KIKIZAKE_ARCH = $previousArch
        $env:KIKIZAKE_FITTED = $previousFitted
    }
    Remove-Item -LiteralPath $inputFile.FullName
}
