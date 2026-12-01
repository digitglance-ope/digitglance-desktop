# Mac App Store: DigitGlance Trade

Trade only. The direct-download build and the Windows, Books and School apps
are not touched by any of this.

## Once, in the Apple Developer account (team 5NPJPGZ77K)

1. Identifiers: register the App ID `com.digitglance.trade` (macOS).
2. Certificates: create **Apple Distribution** and **Mac Installer Distribution**.
   Export both, with their private keys, into ONE `.p12` with a password.
3. Profiles: create a **Mac App Store Connect** provisioning profile for that App ID.
4. App Store Connect: create a new macOS app with that bundle id.

## Once, in this repository's Actions secrets

| Secret | Value |
|---|---|
| `MAS_CERTIFICATES_P12` | the `.p12`, base64 encoded (`base64 -i certs.p12`) |
| `MAS_CERTIFICATES_PASSWORD` | its password |
| `MAS_TRADE_PROVISIONING_PROFILE` | the `.provisionprofile`, base64 encoded |

## Each submission

1. Actions, **Mac App Store (Trade)**, Run workflow.
2. Download the `.pkg` artifact and upload it with Apple's Transporter app.
3. Test it through TestFlight: the till, the back office, DIAA by voice, a file
   upload, and that the till's data survives a restart.
4. Submit in App Store Connect with the review notes and a demo account.

The build number is the workflow's run number, so every run can be uploaded.
Silent receipt printing is Windows only; a Mac prints through the system dialog.
