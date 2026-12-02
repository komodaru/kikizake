param(
    [string]$ExecutorsPath = 'exe',
    [ValidateRange(100, 10000)]
    [int]$TimeoutMilliseconds = 1500
)

$ErrorActionPreference = 'Stop'
$recordings = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'fixtures/opengl_outline_watchdog.txt') |
    Where-Object { $_ -match ' 6000 \| calling$' }
if ($recordings.Count -ne 18) { throw 'Expected 18 native outline inputs' }

$inputPath = New-TemporaryFile
$outputPath = New-TemporaryFile
$processArgs = @{
    ArgumentList = ('"' + $inputPath.FullName + '"')
    RedirectStandardOutput = $outputPath.FullName
    WindowStyle = 'Hidden'
    PassThru = $true
}
try {
    foreach ($arch in 32, 64) {
        $executor = (Resolve-Path -LiteralPath (Join-Path $ExecutorsPath "kikizake_opengl-$arch.exe")).Path
        [IO.File]::WriteAllLines($inputPath.FullName, @('case control', 'glctx 32 choose 0x38 0 32 0 0 32 8',
            'wglx fontoutline w 65 1 100 0', 'end'))
        $process = Start-Process -FilePath $executor @processArgs
        if (!$process.WaitForExit(10000)) {
            $process.Kill()
            $process.WaitForExit()
            throw "OpenGL x$arch control did not return"
        }
        $lines = Get-Content -LiteralPath $outputPath.FullName
        if ($process.ExitCode -ne 0 -or $lines -notcontains 'wglx fontoutline 1 0' -or $lines[-1] -ne 'done') {
            throw "OpenGL x$arch control did not create the outline"
        }

        foreach ($recording in $recordings) {
            $phase, $encoding, $first, $count, $base, $format = (($recording -split ' \| ')[0] -split ' ')[0..5]
            $inputLines = @('case stalled-outline', 'glctx 32 choose 0x38 0 32 0 0 32 8')
            if ($phase -eq '1') { $inputLines += 'gl glNewList 17 0x1300' }
            if ($phase -eq '2') { $inputLines += 'gl glNewList 17 0x1301' }
            $inputLines += @('gl glBegin 0', "wglx fontoutline $encoding $first $count $base $format",
                'gl glEnd', 'end', 'case later', 'end')
            [IO.File]::WriteAllLines($inputPath.FullName, $inputLines)
            $process = Start-Process -FilePath $executor @processArgs
            if ($process.WaitForExit($TimeoutMilliseconds)) {
                throw "OpenGL x$arch unexpectedly returned for $recording"
            }
            $process.Kill()
            $process.WaitForExit()
            $lines = Get-Content -LiteralPath $outputPath.FullName
            if ($lines.Count -ne 2 -or $lines[0] -ne 'kikizake opengl' -or $lines[1] -ne 'case stalled-outline') {
                throw "OpenGL x$arch emitted an unexpected prefix for $recording"
            }
        }
        Write-Output "OpenGL x$arch returned in the control and stalled at the recorded prefix in all 18 primitive cases"
    }
} finally {
    Remove-Item -LiteralPath $inputPath.FullName, $outputPath.FullName
}
