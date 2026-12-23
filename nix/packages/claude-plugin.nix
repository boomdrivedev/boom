# boom's Claude Code plugin: plugins/claude-code of the flake's own tree,
# copied whole, carrying the boom package's revision and no version, so a
# host installs boom and its plugin from one revision
# (a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision;
# a-build-names-its-revision-and-takes-nothing-from-outside-its-tree;
# plugins-come-from-the-tools-flake). Its hook calls `boom` from PATH, the
# boom of the same revision beside it.
{
  lib,
  stdenvNoCC,
  boom,
  src,
}:
stdenvNoCC.mkDerivation {
  name = "boom-claude-plugin";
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
    description = "boom's Claude Code plugin: every session in a registered repository starts with how to read its rules";
    homepage = "https://github.com/boomdrivedev/boom";
    license = [
      lib.licenses.mit
      lib.licenses.asl20
    ];
  };
}
