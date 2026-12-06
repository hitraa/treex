#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif
#ifndef BinPath
  #define BinPath "..\..\target\x86_64-pc-windows-msvc\release\treex.exe"
#endif
#ifndef OutputDir
  #define OutputDir "..\.."
#endif

[Setup]
AppId={{8D4F3C2A-9E1B-4B7A-9C21-3A6F4E8B2D10}
AppName=treex
AppVersion={#AppVersion}
AppVerName=treex {#AppVersion}
AppPublisher=Hitraa Technologies
AppPublisherURL=https://github.com/hitraa/treex
AppSupportURL=https://github.com/hitraa/treex/issues
AppUpdatesURL=https://github.com/hitraa/treex/releases
DefaultDirName={autopf}\Hitraa Technologies\treex
DefaultGroupName=treex
DisableProgramGroupPage=yes
LicenseFile=..\..\LICENSE
OutputDir={#OutputDir}
OutputBaseFilename=treex-v{#AppVersion}-x86_64-pc-windows-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ChangesEnvironment=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "addtopath"; Description: "Add treex to PATH"; GroupDescription: "System integration:"

[Files]
Source: "{#BinPath}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Registry]
Root: HKCU; Subkey: "Environment"; ValueType: expandsz; ValueName: "Path"; ValueData: "{olddata};{app}"; Tasks: addtopath; Check: NeedsAddPath(ExpandConstant('{app}'))

[Code]
function NeedsAddPath(Param: string): boolean;
var
  OrigPath: string;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', OrigPath) then
  begin
    Result := True;
    exit;
  end;
  Result := Pos(';' + Uppercase(Param) + ';', ';' + Uppercase(OrigPath) + ';') = 0;
end;
