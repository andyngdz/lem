use url::Url;
use wry::NewWindowResponse;

const LEM_HOSTS: [&str; 3] = ["facebook.com", "messenger.com", "m.me"];
const OUTBOUND_REDIRECT_HOSTS: [&str; 3] = ["l.facebook.com", "lm.facebook.com", "l.messenger.com"];
const OUTBOUND_REDIRECT_PATH: &str = "/l.php";
const OUTBOUND_TARGET_QUERY: &str = "u";

#[derive(Debug, Clone, PartialEq, Eq)]
enum LinkRoute {
    AllowInWebview,
    OpenExternally { url: String },
}

/// Handles regular webview navigation requests.
pub(super) fn handle_navigation(url: &str) -> bool {
    match route_regular_navigation(url) {
        LinkRoute::AllowInWebview => true,
        LinkRoute::OpenExternally { url } => open_external_url_or_allow_navigation(&url),
    }
}

/// Handles popups requested by `window.open`.
pub(super) fn handle_new_window_request(url: &str) -> NewWindowResponse {
    match route_new_window_request(url) {
        LinkRoute::AllowInWebview => NewWindowResponse::Allow,
        LinkRoute::OpenExternally { url } => {
            if let Err(error) = webbrowser::open(&url) {
                tracing::warn!(
                    error = %error,
                    url = %url,
                    "failed to open external Lem link in the default browser"
                );
                return NewWindowResponse::Allow;
            }

            NewWindowResponse::Deny
        }
    }
}

fn route_regular_navigation(url: &str) -> LinkRoute {
    let Some(parsed_url) = parse_http_url(url) else {
        return LinkRoute::AllowInWebview;
    };

    route_http_url(&parsed_url)
}

fn route_new_window_request(url: &str) -> LinkRoute {
    let Some(parsed_url) = parse_http_url(url) else {
        return LinkRoute::AllowInWebview;
    };

    route_http_url(&parsed_url)
}

fn route_http_url(url: &Url) -> LinkRoute {
    if let Some(target_url) = outbound_redirect_target(url) {
        return LinkRoute::OpenExternally { url: target_url };
    }

    if is_lem_site(url) {
        LinkRoute::AllowInWebview
    } else {
        LinkRoute::OpenExternally {
            url: url.to_string(),
        }
    }
}

fn open_external_url_or_allow_navigation(url: &str) -> bool {
    match webbrowser::open(url) {
        Ok(()) => false,
        Err(error) => {
            tracing::warn!(
                error = %error,
                url = %url,
                "failed to open external Lem link in the default browser"
            );
            true
        }
    }
}

fn parse_http_url(url: &str) -> Option<Url> {
    let parsed_url = Url::parse(url).ok()?;

    if matches!(parsed_url.scheme(), "http" | "https") {
        Some(parsed_url)
    } else {
        None
    }
}

fn outbound_redirect_target(url: &Url) -> Option<String> {
    if !is_outbound_redirect(url) {
        return None;
    }

    let target_url = url.query_pairs().find_map(|(query_name, query_value)| {
        if query_name == OUTBOUND_TARGET_QUERY {
            Some(query_value.into_owned())
        } else {
            None
        }
    })?;
    let parsed_target_url = parse_http_url(&target_url)?;

    Some(parsed_target_url.to_string())
}

fn is_outbound_redirect(url: &Url) -> bool {
    url.path() == OUTBOUND_REDIRECT_PATH
        && url.host_str().is_some_and(|host_name| {
            let normalized_host = host_name.to_ascii_lowercase();
            OUTBOUND_REDIRECT_HOSTS
                .iter()
                .any(|redirect_host| normalized_host == *redirect_host)
        })
}

fn is_lem_site(url: &Url) -> bool {
    url.host_str().is_some_and(|host_name| {
        let normalized_host = host_name.to_ascii_lowercase();
        LEM_HOSTS
            .iter()
            .any(|lem_host| is_domain_or_subdomain(&normalized_host, lem_host))
    })
}

fn is_domain_or_subdomain(host_name: &str, domain: &str) -> bool {
    host_name == domain
        || host_name
            .strip_suffix(domain)
            .is_some_and(|prefix| prefix.ends_with('.'))
}

#[cfg(test)]
mod tests {
    use super::{LinkRoute, route_new_window_request, route_regular_navigation};

    #[test]
    fn regular_external_link_opens_externally() {
        let route = route_regular_navigation("https://example.com/article");

        assert_eq!(
            route,
            LinkRoute::OpenExternally {
                url: "https://example.com/article".to_owned()
            }
        );
    }

    #[test]
    fn facebook_outbound_redirect_opens_decoded_target() {
        let route = route_regular_navigation(
            "https://l.facebook.com/l.php?u=https%3A%2F%2Fexample.com%2Fstory%3Fa%3D1",
        );

        assert_eq!(
            route,
            LinkRoute::OpenExternally {
                url: "https://example.com/story?a=1".to_owned()
            }
        );
    }

    #[test]
    fn messenger_redirect_opens_decoded_target() {
        let route = route_regular_navigation(
            "https://l.messenger.com/l.php?u=https%3A%2F%2Fexample.com%2Fchat-link",
        );

        assert_eq!(
            route,
            LinkRoute::OpenExternally {
                url: "https://example.com/chat-link".to_owned()
            }
        );
    }

    #[test]
    fn facebook_messages_navigation_stays_in_webview() {
        let route = route_regular_navigation("https://www.facebook.com/messages/t/123");

        assert_eq!(route, LinkRoute::AllowInWebview);
    }

    #[test]
    fn messenger_popup_stays_in_webview_session() {
        let route = route_new_window_request("https://www.messenger.com/call/123");

        assert_eq!(route, LinkRoute::AllowInWebview);
    }

    #[test]
    fn external_popup_opens_externally() {
        let route = route_new_window_request("https://example.com/popup");

        assert_eq!(
            route,
            LinkRoute::OpenExternally {
                url: "https://example.com/popup".to_owned()
            }
        );
    }

    #[test]
    fn non_http_regular_navigation_stays_in_webview() {
        let route = route_regular_navigation("about:blank");

        assert_eq!(route, LinkRoute::AllowInWebview);
    }

    #[test]
    fn invalid_regular_navigation_stays_in_webview() {
        let route = route_regular_navigation("not a url");

        assert_eq!(route, LinkRoute::AllowInWebview);
    }
}
