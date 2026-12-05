param([string]$ExecutorsPath = 'exe')

$ErrorActionPreference = 'Stop'

$inputLines = [Collections.Generic.List[string]]::new()
$cases = [Collections.Generic.List[object]]::new()
$fixture = Join-Path $PSScriptRoot 'fixtures/d2d_linear_clamp_phase.txt'
foreach ($line in Get-Content -LiteralPath $fixture) {
    if ($line -match '^\s*(#|$)') { continue }
    $name, $size, $gamma, $step, $points, $transform, $samples = $line -split '\s*\|\s*'
    if (!$samples) { throw "Invalid linear clamp phase recording $line" }

    $width, $height = $size.Split(' ') -as [int[]]

    # The duplicate stops make the two sampled texels pure red and green.
    $red = '255 0 0 255'
    $green = '0 255 0 255'
    foreach ($reverse in $false, $true) {
        $first, $second = if ($reverse) { $green, $red } else { $red, $green }
        $caseName = "$name-$reverse"
        $inputLines.AddRange([string[]]@(
            "case $caseName", "d2target $size", 'd2clear 0 0 0 0',
            'd2path 0 alt m -32 -32 32 -31 31 32 -32 31 z', 'd2aa aliased',
            "d2xform $transform",
            "d2gradg 0 lin $gamma clamp $points 4 0 $first $step $first $step $second 1 $second",
            'd2read', 'end'
        ))
        $cases.Add(@{ Name = $caseName; Reverse = $reverse; Width = $width; Height = $height; Samples = $samples -split ' ' })
    }
}
if ($cases.Count -eq 0) { throw 'No Direct2D linear clamp phase cases' }

$expectedLines = 2
foreach ($case in $cases) { $expectedLines += 5 + $case.Height }

$inputFile = New-TemporaryFile
try {
    [IO.File]::WriteAllLines($inputFile.FullName, $inputLines)
    foreach ($arch in 32, 64) {
        $executor = (Resolve-Path -LiteralPath (Join-Path $ExecutorsPath "kikizake_d2dgradientmap-$arch.exe")).Path
        $output = & $executor $inputFile.FullName
        if ($LASTEXITCODE -ne 0 -or $output.Count -ne $expectedLines -or
            $output[0] -cne 'kikizake d2dgradientmap' -or $output[-1] -cne 'done') {
            throw "Direct2D x$arch did not return every linear clamp phase case"
        }

        $index = 1
        $checked = 0
        foreach ($case in $cases) {
            if ($output[$index] -cne "case $($case.Name)" -or
                $output[$index + 1] -cne 'target 00000000' -or
                $output[$index + 2] -cne 'path 00000000 00000000' -or
                $output[$index + 3] -cne 'end 00000000' -or
                $output[$index + 4] -cne "px 0 $($case.Width) $($case.Height) 32") {
                throw "Direct2D x$arch returned an invalid frame for $($case.Name)"
            }
            foreach ($sample in $case.Samples) {
                $x, $y, $weight = $sample.Split(',') -as [int[]]
                $red = (255 * (256 - $weight)) -shr 8
                $green = (255 * $weight) -shr 8
                if ($case.Reverse) { $red, $green = $green, $red }
                $expected = '00{0:x2}{1:x2}ff' -f $green, $red
                $actual = $output[$index + 5 + $y].Substring(8 * $x, 8)
                if ($actual -cne $expected) {
                    throw "Direct2D x$arch $($case.Name) pixel ($x, $y) expected $expected, got $actual"
                }
                $checked++
            }
            $index += 5 + $case.Height
        }
        Write-Output "Direct2D x$arch linear clamp phase passed $checked pixel checks"
    }
} finally {
    Remove-Item -LiteralPath $inputFile.FullName
}
