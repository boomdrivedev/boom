# shellcheck shell=sh
# boom's plugin on each login's CLAUDE_CODE_PLUGIN_DIRS (design 4 of the
# change booms-flake-gives-a-host-module): boom.nix puts these lines in
# `environment.extraInit` after the line that names the folder,
# `boom_plugin`, so every login shell runs them, the one flume reads each
# agent's environment from among them. Where the folder is on the host and
# not already there, they put it ahead of the folders already there, once,
# and export the variable; otherwise they leave the environment as it is.
# They leave no variable of their own set. boomdrivedev/boomdrive's
# nix/modules/plugin-dirs.sh at f947de93, for boom's folder.
if [ -d "${boom_plugin-}" ]; then
  case ":${CLAUDE_CODE_PLUGIN_DIRS-}:" in
  *":$boom_plugin:"*) ;;
  *)
    CLAUDE_CODE_PLUGIN_DIRS="$boom_plugin${CLAUDE_CODE_PLUGIN_DIRS:+:$CLAUDE_CODE_PLUGIN_DIRS}"
    export CLAUDE_CODE_PLUGIN_DIRS
    ;;
  esac
fi
unset boom_plugin
