# boom's Claude Code plugin: plugins/claude-code of the flake's own tree,
# copied whole, at the boom package's version, so a host installs boom and
# its plugin from one tag at one version
# (a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version;
# plugins-come-from-the-tools-flake). Its hook calls `boom` from PATH, the
# boom of the same release beside it.
{
  lib,
  stdenvNoCC,
  boom,
  src,
}:
stdenvNoCC.mkDerivation {
  pname = "boom-claude-plugin";
  inherit (boom) version;
  inherit src;
  dontUnpack = true;
  dontConfigure = true;
  dontBuild = true;
  installPhase = ''
    runHook preInstall
    cp -R "$src" "$out"
    chmod -R u+w "$out"
    runHook postInstall
  '';
  passthru = { inherit (boom) revision; };
  meta = {
    description = "boom's Claude Code plugin: every session in a declared repository starts with its claims";
    homepage = "https://github.com/boomdrivedev/boom";
    license = [
      lib.licenses.mit
      lib.licenses.asl20
    ];
  };
}
