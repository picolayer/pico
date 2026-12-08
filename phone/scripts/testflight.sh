#!/bin/sh
# Builds the iPhone app for the App Store and uploads it to TestFlight: the release workflow runs
# it on a tag, and it runs the same on a Mac. Signed with Pico's own Apple Distribution
# certificate (in a keychain already) and its three App Store profiles: the app's, its Live
# Activity's (the Dynamic Island, the controls) and its camera's. Run from phone/, after
# `xcodegen generate`.
#
#   TEAM_ID              the Apple developer team (YT4AC6762J)
#   APP_PROFILE          the name of the App Store profile for com.picolayer.Pico
#   ACTIVITY_PROFILE     the name of the one for com.picolayer.Pico.Activity
#   CAMERA_PROFILE       the name of the one for com.picolayer.Pico.Camera
#   ASC_KEY_ID, ASC_ISSUER_ID, ASC_KEY_PATH
#                        the App Store Connect API key "Pico CI" (its .p8 file)
#   VERSION              the version, plain numbers (0.1.0)
#   BUILD                the build number; each upload a bigger one (default: the time, UTC)
#   OUT                  where the archive goes (default: a new temporary folder)
set -eu

: "${TEAM_ID:?}" "${APP_PROFILE:?}" "${ACTIVITY_PROFILE:?}" "${CAMERA_PROFILE:?}" "${ASC_KEY_ID:?}" "${ASC_ISSUER_ID:?}" "${ASC_KEY_PATH:?}" "${VERSION:?}"
BUILD="${BUILD:-$(date -u +%Y%m%d%H%M)}"
OUT="${OUT:-$(mktemp -d)}"

# Each target's own profile: PROVISIONING_PROFILE_SPECIFIER names the one for the target it's
# building ($(TARGET_NAME) is Pico, PicoActivity or PicoCamera).
xcodebuild archive -project Pico.xcodeproj -scheme Pico -configuration Release \
  -destination 'generic/platform=iOS' -archivePath "$OUT/Pico.xcarchive" \
  CODE_SIGN_STYLE=Manual DEVELOPMENT_TEAM="$TEAM_ID" CODE_SIGN_IDENTITY="Apple Distribution" \
  'PROVISIONING_PROFILE_SPECIFIER=$(PICO_PROFILE_$(TARGET_NAME))' \
  PICO_PROFILE_Pico="$APP_PROFILE" PICO_PROFILE_PicoActivity="$ACTIVITY_PROFILE" PICO_PROFILE_PicoCamera="$CAMERA_PROFILE" \
  MARKETING_VERSION="$VERSION" CURRENT_PROJECT_VERSION="$BUILD" | tail -20

plist="$OUT/ExportOptions.plist"
rm -f "$plist"
/usr/libexec/PlistBuddy -c 'Add :method string app-store-connect' \
  -c 'Add :destination string upload' -c 'Add :signingStyle string manual' \
  -c "Add :teamID string $TEAM_ID" -c 'Add :provisioningProfiles dict' \
  -c "Add :provisioningProfiles:com.picolayer.Pico string $APP_PROFILE" \
  -c "Add :provisioningProfiles:com.picolayer.Pico.Activity string $ACTIVITY_PROFILE" \
  -c "Add :provisioningProfiles:com.picolayer.Pico.Camera string $CAMERA_PROFILE" "$plist"
xcodebuild -exportArchive -archivePath "$OUT/Pico.xcarchive" \
  -exportOptionsPlist "$plist" -exportPath "$OUT/export" \
  -authenticationKeyPath "$ASC_KEY_PATH" -authenticationKeyID "$ASC_KEY_ID" \
  -authenticationKeyIssuerID "$ASC_ISSUER_ID"
echo "Uploaded Pico $VERSION ($BUILD) to TestFlight."
