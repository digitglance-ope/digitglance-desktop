//! Links that ask for a new window (`target="_blank"`, `window.open`).
//!
//! Without a handler, Tauri (wry) on Windows REFUSES every new-window request,
//! so such a link silently does nothing. DigitGlance Coop leans on them: "Print
//! receipt" opens the receipt PDF, a membership card's "Download or print"
//! opens the print page, an activation document or an AGM expense receipt opens
//! in a new tab, and the sign-in footer links to the privacy policy and terms.
//!
//! A product listed in [`IN_APP_HOSTS`] gets this policy on its main window:
//!
//! - a page on the product's own site (`https://<host>/...`) opens in a new app
//!   window. It must stay in the app: it needs the signed-in session, which
//!   lives in the app's WebView2 profile, not in the person's browser;
//! - any other web address, `mailto:` or `tel:` opens in the default browser
//!   (or mail app), the same as a link to another site in a browser tab;
//! - anything else (`file:`, `javascript:`, `about:` ...) is refused.
//!
//! Such a product declares its main window with `"create": false` in
//! `tauri.<product>.conf.json`, and [`create_windows`] builds it here with the
//! handler attached (a window that Tauri creates from the config cannot take
//! one). The new windows get no capability, so they have no IPC at all, like
//! the main window's remote pages. Products not listed are unchanged.

use std::sync::atomic::{AtomicU32, Ordering};

use tauri::webview::{NewWindowFeatures, NewWindowResponse};
use tauri::{AppHandle, Manager, Runtime, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

/// Bundle identifier -> the one host that product's web app runs on.
pub const IN_APP_HOSTS: &[(&str, &str)] = &[("com.digitglance.coop", "coop.digitglance.com")];

/// Where a requested new window goes.
#[derive(Debug, PartialEq, Eq)]
pub enum Target {
    /// A new app window (the product's own pages).
    InApp,
    /// The default browser or mail app.
    External,
    /// Nowhere.
    Refuse,
}

/// The host a product's links are kept in, if the product uses this policy.
pub fn home_host(identifier: &str) -> Option<&'static str> {
    IN_APP_HOSTS
        .iter()
        .find(|(id, _)| *id == identifier)
        .map(|(_, host)| *host)
}

/// Decides where a new-window request for `url` goes.
pub fn classify(url: &Url, home: &str) -> Target {
    match url.scheme() {
        "https" if url.host_str() == Some(home) => Target::InApp,
        // A file the page made itself (blob:https://<host>/<id>) exists only in
        // this app's WebView, so it can only be shown here.
        "blob" => match Url::parse(url.path()) {
            Ok(inner) if inner.scheme() == "https" && inner.host_str() == Some(home) => {
                Target::InApp
            }
            _ => Target::Refuse,
        },
        "http" | "https" | "mailto" | "tel" => Target::External,
        _ => Target::Refuse,
    }
}

/// Builds every window the config leaves to the shell (`"create": false`),
/// with the link policy for this product. A no-op for products not in
/// [`IN_APP_HOSTS`] (their windows are created by Tauri from the config).
pub fn create_windows<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let Some(home) = home_host(&app.config().identifier) else {
        return Ok(());
    };
    let configs: Vec<_> = app
        .config()
        .app
        .windows
        .iter()
        .filter(|w| !w.create)
        .cloned()
        .collect();
    for cfg in configs {
        let builder = WebviewWindowBuilder::from_config(app, &cfg)?;
        with_link_policy(builder, app.clone(), home).build()?;
    }
    Ok(())
}

fn with_link_policy<'a, R: Runtime, M: Manager<R>>(
    builder: WebviewWindowBuilder<'a, R, M>,
    app: AppHandle<R>,
    home: &'static str,
) -> WebviewWindowBuilder<'a, R, M> {
    builder.on_new_window(move |url, features| match classify(&url, home) {
        Target::InApp => match open_app_window(&app, home, features) {
            Ok(window) => NewWindowResponse::Create { window },
            Err(_) => NewWindowResponse::Deny,
        },
        Target::External => {
            let _ = tauri_plugin_opener::open_url(url.as_str(), None::<&str>);
            NewWindowResponse::Deny
        }
        Target::Refuse => NewWindowResponse::Deny,
    })
}

static NEXT_WINDOW: AtomicU32 = AtomicU32::new(1);

/// A new app window for one of the product's own pages. WebView2 navigates it
/// to the requested address once it is handed back as `Create`.
fn open_app_window<R: Runtime>(
    app: &AppHandle<R>,
    home: &'static str,
    features: NewWindowFeatures,
) -> tauri::Result<WebviewWindow<R>> {
    let label = format!("page-{}", NEXT_WINDOW.fetch_add(1, Ordering::Relaxed));
    let product = app
        .config()
        .product_name
        .clone()
        .unwrap_or_else(|| "DigitGlance".into());
    let builder = WebviewWindowBuilder::new(
        app,
        label,
        WebviewUrl::External("about:blank".parse().expect("about:blank")),
    )
    .title(&product)
    .inner_size(1100.0, 820.0)
    .min_inner_size(480.0, 360.0)
    .center()
    // Same WebView2 environment as the opener (required by `Create`), and
    // the page's own size/position if it asked for one.
    .window_features(features)
    .on_document_title_changed(move |window, page_title| {
        let _ = window.set_title(&window_title(&page_title, &product));
    });
    with_link_policy(builder, app.clone(), home).build()
}

/// The page's title, naming the app when the page does not already.
fn window_title(page_title: &str, product: &str) -> String {
    let page_title = page_title.trim();
    if page_title.is_empty() || page_title == "about:blank" {
        product.to_string()
    } else if page_title.contains(product) {
        page_title.to_string()
    } else {
        format!("{page_title} - {product}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: &str = "coop.digitglance.com";

    fn t(url: &str) -> Target {
        classify(&Url::parse(url).unwrap(), HOME)
    }

    #[test]
    fn own_pages_stay_in_the_app() {
        assert_eq!(
            t("https://coop.digitglance.com/app/receipts/1.pdf?inline=1"),
            Target::InApp
        );
        assert_eq!(
            t("https://coop.digitglance.com/app/members/9/card/print"),
            Target::InApp
        );
        assert_eq!(
            t("blob:https://coop.digitglance.com/2b6f0cbe-1d3a-4c55-9d1e-0c7e0a7d3a11"),
            Target::InApp
        );
    }

    #[test]
    fn other_sites_and_mail_go_to_the_browser() {
        assert_eq!(t("https://digitglance.com/privacy"), Target::External);
        assert_eq!(t("https://checkout.paystack.com/abc"), Target::External);
        assert_eq!(t("https://wa.me/2348000000000"), Target::External);
        assert_eq!(t("mailto:support@digitglance.com"), Target::External);
        assert_eq!(t("tel:+2348000000000"), Target::External);
        // Plain http, even to the product's own host, is not the app.
        assert_eq!(t("http://coop.digitglance.com/login"), Target::External);
        // A look-alike host is another site.
        assert_eq!(
            t("https://coop.digitglance.com.evil.example/"),
            Target::External
        );
    }

    #[test]
    fn everything_else_is_refused() {
        assert_eq!(t("file:///C:/Windows/win.ini"), Target::Refuse);
        assert_eq!(t("javascript:alert(1)"), Target::Refuse);
        assert_eq!(t("about:blank"), Target::Refuse);
        assert_eq!(t("blob:https://evil.example/1"), Target::Refuse);
    }

    #[test]
    fn new_windows_are_titled_after_the_page_and_the_app() {
        let p = "DigitGlance Coop";
        assert_eq!(
            window_title("Sign in | DigitGlance Coop", p),
            "Sign in | DigitGlance Coop"
        );
        assert_eq!(
            window_title("receipt-R-0042.pdf", p),
            "receipt-R-0042.pdf - DigitGlance Coop"
        );
        assert_eq!(window_title("  ", p), p);
        assert_eq!(window_title("about:blank", p), p);
    }

    #[test]
    fn only_listed_products_use_the_policy() {
        assert_eq!(home_host("com.digitglance.coop"), Some(HOME));
        for other in [
            "com.digitglance.trade",
            "com.digitglance.books",
            "com.digitglance.school",
            "com.digitglance.desktop",
        ] {
            assert_eq!(home_host(other), None, "{other}");
        }
    }

    /// Each listed product's config must leave its main window to the shell
    /// (or it would be created twice, or without the handler), and its launcher
    /// page must land on the same host the links are kept in.
    #[test]
    fn product_configs_agree_with_the_policy() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut seen = 0;
        for entry in std::fs::read_dir(root).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if !(name.starts_with("tauri.") && name.ends_with(".conf.json")) {
                continue;
            }
            let conf: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let Some(id) = conf["identifier"].as_str() else {
                continue;
            };
            let windows = conf["app"]["windows"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            let deferred = windows
                .iter()
                .any(|w| w["create"] == serde_json::json!(false));
            match home_host(id) {
                Some(host) => {
                    seen += 1;
                    assert!(deferred, "{name}: main window needs \"create\": false");
                    let dist = conf["build"]["frontendDist"].as_str().unwrap();
                    let page = std::fs::read_to_string(root.join(dist).join("index.html")).unwrap();
                    assert!(
                        page.contains(&format!("\"https://{host}/")),
                        "{name}: launcher must land on https://{host}/"
                    );
                }
                None => assert!(
                    !deferred,
                    "{name}: \"create\": false without a link policy opens no window"
                ),
            }
        }
        assert_eq!(seen, IN_APP_HOSTS.len());
    }
}
