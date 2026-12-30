# PowerShell 7. No package binaries are loaded or executed.
param([string]$Package, [string]$OutFile = 'target/win32.tsv')
$ErrorActionPreference='Stop'
$pin = Get-Content -LiteralPath "$PSScriptRoot/metadata.json" -Raw | ConvertFrom-Json
New-Item -ItemType Directory -Path target -Force | Out-Null
if (!$Package) {
    $version = $pin.version
    $id = 'microsoft.windows.sdk.win32metadata'
    $Package = "target/$id.$version.nupkg"
    Invoke-WebRequest -Uri "https://api.nuget.org/v3-flatcontainer/$id/$version/$id.$version.nupkg" -OutFile $Package -MaximumRetryCount 2
}
$expected = $pin.sha256
if ((Get-FileHash -LiteralPath $Package -Algorithm SHA256).Hash -ne $expected) {throw 'Unexpected Win32Metadata package'}
$wdkid = 'microsoft.windows.wdk.win32metadata'
$wdkversion = $pin.wdkversion
$WdkPackage = "target/$wdkid.$wdkversion.nupkg"
if (!(Test-Path -LiteralPath $WdkPackage)) {
    Invoke-WebRequest -Uri "https://api.nuget.org/v3-flatcontainer/$wdkid/$wdkversion/$wdkid.$wdkversion.nupkg" -OutFile $WdkPackage -MaximumRetryCount 2
}
if ((Get-FileHash -LiteralPath $WdkPackage -Algorithm SHA256).Hash -ne $pin.wdksha256) {throw 'Unexpected WdkMetadata package'}
$zip=[IO.Compression.ZipFile]::OpenRead((Resolve-Path -LiteralPath $Package))
$wdkzip=[IO.Compression.ZipFile]::OpenRead((Resolve-Path -LiteralPath $WdkPackage))
$writer=[IO.StreamWriter]::new($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutFile),$false,[Text.UTF8Encoding]::new($false))
try {
 foreach ($file in @('Windows.Win32.winmd','Microsoft.Direct3D.D3D12.winmd','Windows.Wdk.winmd')) {
  $mem=[IO.MemoryStream]::new()
  $source = if ($file -eq 'Windows.Wdk.winmd') {$wdkzip} else {$zip}
  $stream=$source.GetEntry($file).Open()
  $stream.CopyTo($mem)
  $stream.Dispose()
  $mem.Position=0
  $pe=[System.Reflection.PortableExecutable.PEReader]::new($mem)
  $md=[System.Reflection.Metadata.PEReaderExtensions]::GetMetadataReader($pe,[System.Reflection.Metadata.MetadataReaderOptions]::None)
  foreach ($handle in $md.TypeDefinitions) {
   $td=$md.GetTypeDefinition($handle)
   $t=$md.GetString($td.Name)
   $ns=$md.GetString($td.Namespace)
   $iface=($td.Attributes -band [Reflection.TypeAttributes]::Interface) -ne 0
   if (!$iface -and $t -ne 'Apis') {continue}
   if ($iface) {
    foreach ($impl in $td.GetInterfaceImplementations()) {
     $b=$md.GetInterfaceImplementation($impl).Interface
     $rid=[System.Reflection.Metadata.Ecma335.MetadataTokens]::GetRowNumber($b)
     if ($b.Kind -eq 'TypeReference') {
       $base=$md.GetTypeReference([System.Reflection.Metadata.Ecma335.MetadataTokens]::TypeReferenceHandle($rid))
     } elseif($b.Kind -eq 'TypeDefinition') {
       $base=$md.GetTypeDefinition([System.Reflection.Metadata.Ecma335.MetadataTokens]::TypeDefinitionHandle($rid))
     } else {throw "Unexpected base of $t"}
     $writer.WriteLine(("$file","base",$ns,$t,$md.GetString($base.Name),$md.GetString($base.Namespace),'') -join "`t")
    }
   }
   foreach ($mh in $td.GetMethods()) {
    $m=$md.GetMethodDefinition($mh)
    $name=$md.GetString($m.Name)
    if (($m.Attributes -band [Reflection.MethodAttributes]::MemberAccessMask) -ne [Reflection.MethodAttributes]::Public) {continue}
    $dll='';$ep='';$kind='method'
    if (!$iface) {
     $import=$m.GetImport()
     if ($import.Module.IsNil) {throw "No module for $name"}
     $dll=$md.GetString($md.GetModuleReference($import.Module).Name)
     $ep=$md.GetString($import.Name)
     $kind='function'
    }
    $writer.WriteLine(($file,$kind,$ns,$t,$name,$dll,$ep) -join "`t")
   }
  }
  $pe.Dispose()
 }
} finally { $writer.Dispose(); $zip.Dispose(); $wdkzip.Dispose() }
