#!/bin/sh
# Epic Games Store, @PLATFORM@: @ID@ version @VERSION@. Written by `ignis build`.
#
# First set EPIC_CLIENT_ID and EPIC_CLIENT_SECRET (Developer Portal, Product Settings, BPT credentials).
# They belong to the upload tool; never put them into a file of the game.
#   sh upload-@PLATFORM@.sh <BuildPatchTool>           shows the builds that Epic has already. Uploads nothing.
#   sh upload-@PLATFORM@.sh <BuildPatchTool> upload    uploads this one to the Dev sandbox.
# No player gets anything from an upload: a person sets a build live in the Developer Portal.
set -eu
[ $# -ge 1 ] || { sed -n 2,8p "$0"; exit 2; }
: "${EPIC_CLIENT_ID:?is not set}" "${EPIC_CLIENT_SECRET:?is not set}"
export EPIC_CLIENT_SECRET
tool=$1 what=${2:-list}
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)/@PLATFORM@
cloud=$here/cloud-@PLATFORM@
set -- "-OrganizationId=@ORGANIZATION@" "-ProductId=@PRODUCT@" "-ArtifactId=@ARTIFACT@" \
    "-ClientId=$EPIC_CLIENT_ID" "-ClientSecretEnvVar=EPIC_CLIENT_SECRET"
case $what in
list) exec "$tool" "$@" -mode=ListBinaries ;;
upload) ;;
*) echo 'the second word is "upload" or nothing' >&2; exit 2 ;;
esac
if [ ! -f "$root/@PROGRAM@" ]; then
    echo "$root/@PROGRAM@ is missing: compile the launcher first (launcher-src/NEXT-STEPS.txt)" >&2
    exit 1
fi
if [ -s "$here/programs-@PLATFORM@.txt" ]; then
    set -- "$@" "-FileAttributeList=$here/programs-@PLATFORM@.txt"
fi
rm -rf "$cloud"
"$tool" "$@" -mode=UploadBinary "-BuildRoot=$root" "-CloudDir=$cloud" "-BuildVersion=@BUILD@" \
    "-AppLaunch=@PROGRAM@" "-AppArgs=" "-FileIgnoreList=$here/leave-out.txt"
rm -rf "$cloud"
