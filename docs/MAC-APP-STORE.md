# Mac App Store: DigitGlance Trade

Trade only. The direct-download build and the Windows, Books and School apps
are not touched by any of this.

The Mac app is in the SAME App Store record as the iPhone and iPad app (Apple
ID 6802106033), so its bundle id is `com.digitglance.trade.mobile`. Like the
Mac version submitted in September 2026, it opens the web app in one window.
The offline till, which the direct-download app opens, is not in it.

## The Mac that already has the certificates

Needs **Apple Distribution** and **3rd Party Mac Developer Installer** (team
5NPJPGZ77K) in its keychain, and the Mac App Store provisioning profile.

```
npm install
npx tauri icon assets/trade-icon-source.png -o src-tauri/icons/trade
npx tauri build --target universal-apple-darwin --features store --bundles app --config src-tauri/tauri.trade.conf.json --config src-tauri/tauri.trade.appstore.conf.json --config '{"bundle":{"macOS":{"bundleVersion":"NUMBER"}}}'
scripts/mas-package.sh "DigitGlance Trade" com.digitglance.trade.mobile <the .provisionprofile>
```

NUMBER must be above every build number already uploaded for the Mac app.

## Or in GitHub Actions

| Secret | Value |
|---|---|
| `MAS_CERTIFICATES_P12` | both certificates with their keys in one `.p12`, base64 encoded |
| `MAS_CERTIFICATES_PASSWORD` | its password |
| `MAS_TRADE_PROVISIONING_PROFILE` | the `.provisionprofile`, base64 encoded |

Actions, **Mac App Store (Trade)**, Run workflow, then download the `.pkg`.

## Then

1. Upload the `.pkg` with Apple's Transporter app.
2. Test it through TestFlight: sign in, DIAA by voice, a file upload, a print.
3. Submit in App Store Connect with the review notes and a demo account.
