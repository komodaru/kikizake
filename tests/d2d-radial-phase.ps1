param([string]$ExecutorsPath = 'exe')

$ErrorActionPreference = 'Stop'
$cases = [Collections.Generic.List[object]]::new()
$inputLines = [Collections.Generic.List[string]]::new()
$recordings = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'fixtures/d2d_radial_phase.txt') |
    Where-Object { $_ -and !$_.StartsWith('#') }
foreach ($line in $recordings) {
    $parameter, $shift, $steps, $expected = $line -split ' '
    $position = [int]$shift
    $value = [BitConverter]::Int32BitsToSingle(0x40400000 + [int]$steps)
    $decimal = $value.ToString('R', [Globalization.CultureInfo]::InvariantCulture)
    $center = '3'
    $radius = '3'
    if ($parameter -eq 'center') { $center = $decimal } else { $radius = $decimal }
    foreach ($axis in 'x', 'y') {
        $name = "axial-$axis-$parameter-$shift-$steps"
        if ($axis -eq 'x') {
            $transform = "1 0 0 1 $position 0"
            $ellipse = "$center 2.5 0 0 $radius 3.5"
        } else {
            $transform = "1 0 0 1 0 $position"
            $ellipse = "2.5 $center 0 0 3.5 $radius"
        }
        $inputLines.AddRange([string[]]@("case $name", 'd2target 20 20', 'd2clear 0 0 0 0', 'd2aa aliased',
            "d2xform $transform", "d2grad -20 -20 30 30 rad 22 clamp $ellipse 2 0 0 0 0 255 1 0 255 255 255",
            'd2read', 'end'))
        $cases.Add(@{ Name = $name; Axis = $axis; Shift = $position; Blue = $expected -join ' ' })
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
            $blue = foreach ($offset in 0..5) {
                $along = $case.Shift + $offset
                if ($case.Axis -eq 'x') { $x, $y = $along, 2 } else { $x, $y = 2, $along }
                [Convert]::ToInt32($output[$pixels + $y].Substring(8 * $x, 2), 16)
            }
            if (($blue -join ' ') -cne $case.Blue) {
                throw "Direct2D x$arch $($case.Name) expected $($case.Blue), got $blue"
            }
            $index += 24
        }
        Write-Output "Direct2D x$arch matched the axial radial gradient samples in all $($cases.Count) cases"
    }
} finally {
    Remove-Item -LiteralPath $inputFile.FullName
}
