//! The UI has a reserved, non-routable origin. Every resource is part of the
//! compiled desktop binary, including fonts and built-in scenes.
use super::*;
pub(super) const BASE: &str = "https://account-switch.invalid/";
pub(super) const MAIN: &str = "https://account-switch.invalid/popup.html?view=dashboard";
pub(super) const PREVIEW: &str = "https://account-switch.invalid/popup.html?view=dashboard&demo=1";
const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; font-src 'self'; img-src 'self' data: blob:; connect-src 'none'; object-src 'none'; frame-ancestors 'none'; frame-src 'none'; form-action 'none'; base-uri 'none'";
pub(super) fn page(check: bool) -> String {
    let html = include_str!("../../../extension/popup.html");
    let check = if check {
        r#"<script type="module" src="check.js"></script>"#
    } else {
        ""
    };
    html.replace("<title>Codex and Antigravity Account Switcher</title>", &format!(r#"<title>Codex and Antigravity Account Switcher</title><meta name="app-version" content="{}"><script type="module" src="bridge.js"></script>"#,crate::store::VERSION))
        .replace("</head>", &format!("{check}</head>"))
}
fn file<'a>(uri: &str, home: &str, html: &'a str, check: bool) -> Option<(&'static str, &'a [u8])> {
    if uri == home {
        return Some(("text/html; charset=utf-8", html.as_bytes()));
    }
    let key = uri.strip_prefix(BASE)?;
    macro_rules! asset {
        ($path:literal) => {
            include_bytes!(concat!("../../../extension/", $path)).as_slice()
        };
    }
    let body = match key {
        "popup.js" => asset!("popup.js"),
        "insights.js" => asset!("insights.js"),
        "trends.js" => asset!("trends.js"),
        "demo.js" => asset!("demo.js"),
        "locale.js" => asset!("locale.js"),
        "photos.js" => asset!("photos.js"),
        "translation.js" => asset!("translation.js"),
        "vault.js" => asset!("vault.js"),
        "release.js" => asset!("release.js"),
        "bridge.js" => include_bytes!("../../../desktop/bridge.js").as_slice(),
        "check.js" if check => include_bytes!("../../../desktop/check.js").as_slice(),
        "popup.css" => asset!("popup.css"),
        "symbols.svg" => asset!("symbols.svg"),
        "setup.svg" => asset!("setup.svg"),
        "icons/128.png" => asset!("icons/128.png"),
        "fonts/dm-sans.woff2" => asset!("fonts/dm-sans.woff2"),
        "assets/tide.jpg" => asset!("assets/tide.jpg"),
        "assets/summit.jpg" => asset!("assets/summit.jpg"),
        "assets/grove.jpg" => asset!("assets/grove.jpg"),
        "assets/aurora.jpg" => asset!("assets/aurora.jpg"),
        "assets/dune.jpg" => asset!("assets/dune.jpg"),
        _ => return None,
    };
    let mime = match key.rsplit('.').next()? {
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "woff2" => "font/woff2",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" => "image/jpeg",
        _ => return None,
    };
    Some((mime, body))
}
pub(super) fn install(
    env: &ICoreWebView2Environment,
    web: &ICoreWebView2,
    home: &'static str,
    check: bool,
) -> Result<()> {
    let html = page(check);
    let env = env.clone();
    let mut token = 0;
    unsafe {
        web.AddWebResourceRequestedFilter(w!("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
        web.add_WebResourceRequested(&WebResourceRequestedEventHandler::create(Box::new(move|_,args|{
            let Some(args)=args else{return Ok(())};
            let request=args.Request()?;
            let uri=string(|p| request.Uri(p))?;
            let method=string(|p|request.Method(p))?;
            let found=(method=="GET").then(||file(&uri,home,&html,check)).flatten();
            let (mime,body)=found.unwrap_or(("text/plain",b"Resource unavailable"));
            let stream=windows::Win32::UI::Shell::SHCreateMemStream(Some(body)).ok_or_else(||windows::core::Error::from(E_POINTER))?;
            let (code,status)=if found.is_some(){(200,w!("OK"))}else{(404,w!("Not Found"))};
            let headers=HSTRING::from(format!("Content-Type: {mime}\r\nContent-Security-Policy: {POLICY}\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nCache-Control: no-store"));
            let response=env.CreateWebResourceResponse(&stream,code,status,&headers)?;
            args.SetResponse(&response)
        })),&mut token)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedded_route_allowlist() {
        let html = page(false);
        for uri in [
            "file:///auth.json",
            "https://example.org/popup.js",
            "https://account-switch.invalid/../data/index.json",
            "https://account-switch.invalid/check.js",
            PREVIEW,
            "https://account-switch.invalid/background.js",
            "https://account-switch.invalid/popup.js?url=other",
        ] {
            assert!(file(uri, MAIN, &html, false).is_none());
        }
        assert!(file(MAIN, MAIN, &html, false).is_some());
        assert!(html.find("bridge.js").unwrap() < html.find("popup.js").unwrap());
        assert!(!html.contains("check.js"));
        for name in [
            "popup.css",
            "popup.js",
            "bridge.js",
            "icons/128.png",
            "assets/aurora.jpg",
            "fonts/dm-sans.woff2",
        ] {
            assert!(
                !file(&format!("{BASE}{name}"), MAIN, &html, false)
                    .unwrap()
                    .1
                    .is_empty()
            );
        }
    }
}
