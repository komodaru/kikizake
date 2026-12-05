param(
    [string]$ExecutorsPath = 'exe',
    [string]$ModelPath
)

$ErrorActionPreference = 'Stop'
$segments = @(
    @{ Name = 'y-cut'; Endpoints = '34143 68189 -33705 -67507' }
    @{ Name = 'y-cut-reversed'; Endpoints = '-33705 -67507 34143 68189' }
    @{ Name = 'y-cut-preclipped'; Endpoints = '32809 65520 -32720 -65536' }
    @{ Name = 'x-cut'; Endpoints = '68308 42747 -67324 -42023' }
    @{ Name = 'x-cut-reversed'; Endpoints = '-67324 -42023 68308 42747' }
    @{ Name = 'x-cut-preclipped'; Endpoints = '65520 41005 -65536 -40906' }
)
$cases = [Collections.Generic.List[object]]::new()
$dimensions = [Collections.Generic.HashSet[string]]::new()
$inputLines = [Collections.Generic.List[string]]::new()

function Add-GuardCases($name, $width, $height, $device, $draws, $masks) {
    $targets = @(@{ Name = $name; Width = $width; Height = $height; ExplicitViewport = $false })
    if (!$ModelPath) {
        # Hold the viewport fixed while changing the render target on both axes.
        $targets += @{ Name = "$name-larger-target"; Width = $width + 4; Height = $height + 3; ExplicitViewport = $true }
    }
    foreach ($target in $targets) {
        $cases.Add(@{ Target = $target; Width = $width; Height = $height; Draws = $draws; Masks = $masks })
        $inputLines.AddRange([string[]]@(
            "case $($target.Name)", 'd3d 7', "d3ddev $device 32 $($target.Width) $($target.Height)", 'd3drs set 22 1', 'd3drs set 9 1'
        ))
        foreach ($segment in $draws) {
            if ($target.ExplicitViewport) {
                $inputLines.Add("d3dviewport 0 0 $($target.Width) $($target.Height)")
            }
            $inputLines.Add('d3dclear 0xff020509')
            if ($target.ExplicitViewport) {
                $inputLines.Add("d3dviewport 0 0 $width $height")
            }
            $inputLines.Add("d3dline 0xff74d116/0xffe910fa $($segment.Endpoints)")
            $inputLines.Add('d3ddump')
        }
        $inputLines.Add('end')
    }
}

foreach ($line in Get-Content -LiteralPath (Join-Path $PSScriptRoot 'fixtures/d3d7_line_guard_phase.txt')) {
    if ($line -eq '' -or $line.StartsWith('#')) { continue }
    $fields = $line -split '\s+'
    if ($fields.Count -ne 2 + $segments.Count -or
        $fields[0] -cnotmatch '^(?:[4-9]|1[0-6])$' -or $fields[1] -cnotmatch '^(?:[4-9]|1[0-6])$') {
        throw "Invalid line guard recording $line"
    }
    $width, $height = [int]$fields[0], [int]$fields[1]
    $name = "guard-${width}x${height}"
    if (!$dimensions.Add($name)) { throw "Duplicate line guard recording $name" }
    $masks = $fields[2..($fields.Count - 1)]
    foreach ($mask in $masks) {
        if ($mask -cnotmatch '^[0-9a-f]+$' -or $mask.Length -ne 4 * $height) {
            throw "Invalid row mask for $name"
        }
        for ($row = 0; $row -lt $height; $row++) {
            if ([Convert]::ToInt32($mask.Substring(4 * $row, 4), 16) -shr $width) {
                throw "Mask includes pixels outside $name"
            }
        }
    }
    Add-GuardCases $name $width $height 'rgb' $segments $masks
}
if ($dimensions.Count -ne 169) { throw "Expected 169 viewport dimensions, found $($dimensions.Count)" }

$endpointDraws = 0
if (!$ModelPath) {
    # Sliding the endpoints along the same line keeps the exact guard intersections.
    # The 8x8 and 16x16 controls preserve coverage for these endpoint moves.
    $vertical = @(
        $segments[0]
        @{ Name = 'y-positive-end-nearer'; Endpoints = '34142 68187 -33705 -67507' }
        $segments[1]
        @{ Name = 'y-reversed-negative-end-nearer'; Endpoints = '-33704 -67505 34143 68189' }
    )
    $horizontal = @(
        $segments[3]
        @{ Name = 'x-positive-end-farther'; Endpoints = '68364 42782 -67324 -42023' }
        $segments[4]
        @{ Name = 'x-reversed-both-ends-farther'; Endpoints = '-71460 -44608 72444 45332' }
    )
    $controls = @(
        @{
            Width = 4; Height = 7; Draws = $vertical
            Masks = @('0008000000000000000000000000', '0008000800000000000000000000',
                      '0008000800000000000000000000', '0008000000000000000000000000')
        }
        @{
            Width = 8; Height = 8; Draws = $vertical
            Masks = @('00080008001000100020002000400040') * $vertical.Count
        }
        @{
            Width = 15; Height = 8; Draws = $horizontal
            Masks = @('00000000000000010002000c00300040', '00000000000000010002000c00100060',
                      '00000000000000010002000c00300040', '00000000000000010002000c00100060')
        }
        @{
            Width = 16; Height = 16; Draws = $horizontal
            Masks = @('00000000000000010002000c00300040018002000c0030004000800000000000') * $horizontal.Count
        }
    )
    foreach ($device in 'rgb', 'mmx') {
        foreach ($control in $controls) {
            $width, $height = $control.Width, $control.Height
            $name = "guard-endpoints-$device-${width}x${height}"
            Add-GuardCases $name $width $height $device $control.Draws $control.Masks
            $endpointDraws += 2 * $control.Draws.Count
        }
    }
}

$caseFile = [IO.Path]::GetTempFileName()
$oldArch = $env:KIKIZAKE_ARCH
$oldFitted = $env:KIKIZAKE_FITTED
try {
    Set-Content -LiteralPath $caseFile -Value $inputLines -Encoding ascii
    if ($ModelPath) {
        $model = (Resolve-Path -LiteralPath $ModelPath).Path
        $env:KIKIZAKE_ARCH = '32'
        $env:KIKIZAKE_FITTED = '0'
        $output = @(& $model model d3d7wide $caseFile)
    } else {
        $executor = (Resolve-Path -LiteralPath (Join-Path $ExecutorsPath 'kikizake_d3d7wide-32.exe')).Path
        $output = @(& $executor $caseFile)
    }
    if ($LASTEXITCODE -ne 0) { throw "Line guard executor exited $LASTEXITCODE" }
} finally {
    $env:KIKIZAKE_ARCH = $oldArch
    $env:KIKIZAKE_FITTED = $oldFitted
    Remove-Item -LiteralPath $caseFile
}

if ($output.Count -lt 2 -or $output[0] -cnotmatch '^kikizake \S+$') {
    throw 'Missing line guard suite header'
}
$cursor = 1
$differences = [Collections.Generic.List[string]]::new()
foreach ($case in $cases) {
    $target = $case.Target
    $name, $width, $height = $target.Name, $case.Width, $case.Height
    foreach ($header in "case $name", 'd3d ok', 'd3ddev ok') {
        if ($output[$cursor++] -cne $header) { throw "Missing $header in the line guard output" }
    }
    for ($i = 0; $i -lt $case.Draws.Count; $i++) {
        $label = "$name $($case.Draws[$i].Name)"
        if ($target.ExplicitViewport) {
            foreach ($step in 'reset', 'set') {
                if ($output[$cursor++] -cne 'd3dviewport ok') { throw "Viewport $step failed for $label" }
            }
        }
        if ($output[$cursor++] -cne "dd rt $($target.Width) $($target.Height) 32") { throw "Missing pixel dump for $label" }
        $actual = [Text.StringBuilder]::new()
        for ($y = 0; $y -lt $target.Height; $y++) {
            $row = $output[$cursor++]
            if ($null -eq $row -or $row.Length -ne 8 * $target.Width) { throw "Invalid pixel row $y for $label" }
            $bits = 0
            for ($x = 0; $x -lt $target.Width; $x++) {
                $pixel = $row.Substring(8 * $x, 8)
                if ($pixel -ceq '16d17400' -and $x -lt $width -and $y -lt $height) {
                    $bits = $bits -bor (1 -shl $x)
                } elseif ($pixel -cne '09050200') {
                    throw "Unexpected pixel $pixel at $x,$y in $label"
                }
            }
            if ($y -lt $height) { [void]$actual.Append($bits.ToString('x4')) }
        }
        $actual = $actual.ToString()
        if ($actual -cne $case.Masks[$i]) {
            $differences.Add("$label expected $($case.Masks[$i]), got $actual")
        }
    }
}
if ($output[$cursor] -cne 'done' -or $cursor -ne $output.Count - 1) {
    throw 'Unexpected end of line guard output'
}
$total = 0
foreach ($case in $cases) { $total += $case.Draws.Count }
if ($differences.Count) {
    $differences | Select-Object -First 8 | Write-Output
    throw "$($differences.Count) of $total line guard masks differ from the Windows recordings"
}
Write-Output "Verified $total Direct3D 7 line guard masks across $($dimensions.Count) viewport dimensions."
if ($endpointDraws) {
    Write-Output "Verified $endpointDraws endpoint-distance controls on the RGB and MMX devices."
}
