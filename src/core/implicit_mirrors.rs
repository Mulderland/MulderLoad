use crate::config::{MULDERLOAD_CDN, MULDERLOAD_REDIRECT};

fn add_implicit_cdn_mirrors(url: &str, hostname: &str) -> Vec<String> {
    let mut candidates = vec![url.to_string()];

    let rest = &url[("https://".len() + hostname.len())..];

    for cdn in MULDERLOAD_CDN.iter().skip(1) {
        candidates.push(format!("https://{}{}", cdn, rest));
    }

    candidates
}

fn add_implicit_redirect_mirrors(url: &str, hostname: &str, redirect_type: u8) -> Vec<String> {
    let path = &url[("https://".len() + hostname.len() + 1)..];

    MULDERLOAD_REDIRECT
        .iter()
        .filter(|&&redirect| redirect_type != 2 || redirect != "redirect.mulderland.com")
        .map(|redirect| format!("https://{}/{}/{}", redirect, hostname, path))
        .collect()
}

fn requires_redirect(host: &str) -> u8 {
    match host {
        "community.pcgamingwiki.com" | "www.moddb.com" => 1,
        "www.nexusmods.com" => 2,
        _ => 0,
    }
}

pub fn add_implicit_mirrors(urls: &[String]) -> Vec<String> {
    let mut mirrored = Vec::new();

    for url in urls {
        let candidates = match reqwest::Url::parse(url) {
            Ok(parsed) => match parsed.host_str() {
                Some(hostname) => {
                    if hostname == MULDERLOAD_CDN[0] {
                        add_implicit_cdn_mirrors(url, hostname)
                    } else {
                        let redirect_type = requires_redirect(hostname);
                        if redirect_type >= 1 {
                            add_implicit_redirect_mirrors(url, hostname, redirect_type)
                        } else {
                            vec![url.clone()]
                        }
                    }
                }
                None => vec![url.clone()],
            },
            Err(_) => vec![url.clone()],
        };

        for candidate in candidates {
            if !mirrored.contains(&candidate) {
                mirrored.push(candidate);
            }
        }
    }

    mirrored
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mirror(urls: &[&str]) -> Vec<String> {
        add_implicit_mirrors(&urls.iter().map(|url| url.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn test_moddb() {
        let result = mirror(&["https://www.moddb.com/mods/example/downloads/file.zip"]);

        assert_eq!(
            result,
            vec![
                "https://redirect.mulderland.com/www.moddb.com/mods/example/downloads/file.zip",
                "https://redirect.mulderload.eu/www.moddb.com/mods/example/downloads/file.zip",
                "https://redirect.de.mulderload.eu/www.moddb.com/mods/example/downloads/file.zip",
            ]
        );
    }

    #[test]
    fn test_nexusmods() {
        let result = mirror(&["https://www.nexusmods.com/skyrimspecialedition/mods/123"]);

        assert_eq!(
            result,
            vec![
                "https://redirect.mulderload.eu/www.nexusmods.com/skyrimspecialedition/mods/123",
                "https://redirect.de.mulderload.eu/www.nexusmods.com/skyrimspecialedition/mods/123",
            ]
        );
    }

    #[test]
    fn test_cdn() {
        let result = mirror(&["https://cdn.mulderload.eu/files/example.zip"]);

        assert_eq!(
            result,
            vec!["https://cdn.mulderload.eu/files/example.zip", "https://cdn.de.mulderload.eu/files/example.zip",]
        );
    }

    #[test]
    fn test_unknown_cdn() {
        let result = mirror(&[
            "https://server.c-otto.de/baphometsfluch/bs25setup.zip",
            "https://cdn.mulderload.eu/games/broken-sword-25-the-return-of-the-templars/base/bs25setup.zip",
        ]);

        assert_eq!(
            result,
            vec![
                "https://server.c-otto.de/baphometsfluch/bs25setup.zip",
                "https://cdn.mulderload.eu/games/broken-sword-25-the-return-of-the-templars/base/bs25setup.zip",
                "https://cdn.de.mulderload.eu/games/broken-sword-25-the-return-of-the-templars/base/bs25setup.zip"
            ]
        );
    }

    #[test]
    fn test_cdn_unknown() {
        let result = mirror(&[
            "https://cdn.mulderload.eu/games/broken-sword-25-the-return-of-the-templars/base/bs25setup.zip",
            "https://server.c-otto.de/baphometsfluch/bs25setup.zip",
        ]);

        assert_eq!(
            result,
            vec![
                "https://cdn.mulderload.eu/games/broken-sword-25-the-return-of-the-templars/base/bs25setup.zip",
                "https://cdn.de.mulderload.eu/games/broken-sword-25-the-return-of-the-templars/base/bs25setup.zip",
                "https://server.c-otto.de/baphometsfluch/bs25setup.zip"
            ]
        );
    }

    #[test]
    fn test_cdn_unknown_moddb() {
        let result = mirror(&[
            "https://cdn.mulderload.eu/games/broken-sword-25-the-return-of-the-templars/base/bs25setup.zip",
            "https://server.c-otto.de/baphometsfluch/bs25setup.zip",
            "https://www.moddb.com/mods/templargfxs-acm-overhaul/downloads/acmo-v6-moddb-sep2020",
        ]);

        assert_eq!(
            result,
            vec![
                "https://cdn.mulderload.eu/games/broken-sword-25-the-return-of-the-templars/base/bs25setup.zip",
                "https://cdn.de.mulderload.eu/games/broken-sword-25-the-return-of-the-templars/base/bs25setup.zip",
                "https://server.c-otto.de/baphometsfluch/bs25setup.zip",
                "https://redirect.mulderland.com/www.moddb.com/mods/templargfxs-acm-overhaul/downloads/acmo-v6-moddb-sep2020",
                "https://redirect.mulderload.eu/www.moddb.com/mods/templargfxs-acm-overhaul/downloads/acmo-v6-moddb-sep2020",
                "https://redirect.de.mulderload.eu/www.moddb.com/mods/templargfxs-acm-overhaul/downloads/acmo-v6-moddb-sep2020"
            ]
        );
    }

    #[test]
    fn test_unknown() {
        let original = "https://example.com/files/example.zip";
        assert_eq!(mirror(&[original]), vec![original]);
    }

    #[test]
    fn test_invalid_url() {
        let original = "not-a-valid-url";
        assert_eq!(mirror(&[original]), vec![original]);
    }

    #[test]
    fn test_no_duplicate_mirrors() {
        let result =
            mirror(&["https://cdn.mulderload.eu/files/example.zip", "https://cdn.de.mulderload.eu/files/example.zip"]);

        assert_eq!(
            result,
            vec!["https://cdn.mulderload.eu/files/example.zip", "https://cdn.de.mulderload.eu/files/example.zip",]
        );
    }
}
