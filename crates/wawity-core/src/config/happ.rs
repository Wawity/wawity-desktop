use base64::{engine::general_purpose, Engine as _};

use crate::engine::is_proxy_line;

pub const ENCRYPTED_MSG: &str = "Happ encrypted link (happ://crypt…): the payload is RSA-encrypted with a key that exists only inside the Happ app, so third-party clients cannot open it by design. Запроси у провайдера обычный (незашифрованный) URL подписки — он есть всегда: crypt-обёртка генерируется из обычной ссылки. Обычный URL обычно виден в личном кабинете или боте провайдера.";

#[derive(Debug)]
pub enum HappResolved {
    Passthrough,
    Url(String),
    Body(String),
}

enum Payload {
    Encrypted,
    SubUrl(String),
    Links(Vec<String>),
}

pub fn prepare_url(input: &str) -> Result<HappResolved, String> {
    let s = input.trim();
    if !s.to_ascii_lowercase().starts_with("happ://") {
        return Ok(HappResolved::Passthrough);
    }
    match decode_payload(s)? {
        Payload::Encrypted => Err(ENCRYPTED_MSG.to_string()),
        Payload::SubUrl(u) => Ok(HappResolved::Url(u)),
        Payload::Links(lines) => {
            if lines.is_empty() {
                Err(
                    "happ:// link payload contained no recognizable proxy link \
                     or subscription URL"
                        .into(),
                )
            } else {
                Ok(HappResolved::Body(lines.join("\n")))
            }
        }
    }
}

pub fn unwrap_body(body: &str) -> Result<String, String> {
    if !body.to_ascii_lowercase().contains("happ://") {
        return Ok(body.to_string());
    }
    let mut out: Vec<&str> = Vec::new();
    let mut resolved: Vec<String> = Vec::new();
    let mut saw_happ = false;
    for line in body.lines() {
        let t = line.trim();
        if t.to_ascii_lowercase().starts_with("happ://") {
            saw_happ = true;
            match decode_payload(t)? {
                Payload::Encrypted => return Err(ENCRYPTED_MSG.to_string()),
                Payload::SubUrl(_) => {}
                Payload::Links(links) => {
                    for l in links {
                        resolved.push(l);
                    }
                }
            }
        } else if !t.is_empty() {
            out.push(t);
        }
    }
    if !saw_happ {
        return Ok(body.to_string());
    }
    let mut result = out.into_iter().collect::<Vec<_>>();
    result.extend(resolved.iter().map(String::as_str));
    Ok(result.join("\n"))
}

fn decode_payload(link: &str) -> Result<Payload, String> {
    let rest = link["happ://".len()..].trim();
    let (scheme, payload) = match rest.find('/') {
        Some(i) => (rest[..i].to_ascii_lowercase(), rest[i + 1..].trim()),
        None => (rest.to_ascii_lowercase(), ""),
    };
    if scheme.starts_with("crypt") {
        return Ok(Payload::Encrypted);
    }
    if payload.is_empty() {
        return Err(format!("happ://{}/ link has an empty payload", scheme));
    }

    let percent = urlencoding::decode(payload)
        .map(|c| c.into_owned())
        .unwrap_or_else(|_| payload.to_string());
    if let Some(p) = classify_text(&percent) {
        return Ok(p);
    }
    if let Some(decoded) = decode_base64_variants(payload) {
        if let Some(p) = classify_text(&decoded) {
            return Ok(p);
        }
        let lines = extract_proxy_lines(&decoded);
        if !lines.is_empty() {
            return Ok(Payload::Links(lines));
        }
    }
    let lines = extract_proxy_lines(&percent);
    if !lines.is_empty() {
        return Ok(Payload::Links(lines));
    }
    Err(format!(
        "happ:// link payload did not contain a proxy link or subscription \
         URL (scheme: happ://{}/…)",
        scheme
    ))
}

fn classify_text(text: &str) -> Option<Payload> {
    let t = text.trim();
    if t.starts_with("http://") || t.starts_with("https://") {
        let end = t.find(char::is_whitespace).unwrap_or(t.len());
        let url = t[..end].trim_end_matches([',', ')', ';']);
        return Some(Payload::SubUrl(url.to_string()));
    }
    if is_proxy_line(t) {
        return Some(Payload::Links(extract_proxy_lines(t)));
    }
    None
}

fn extract_proxy_lines(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && is_proxy_line(l))
        .map(String::from)
        .collect()
}

fn decode_base64_variants(s: &str) -> Option<String> {
    let cleaned: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    let padded = pad_base64(&cleaned);
    let decoded = general_purpose::STANDARD
        .decode(cleaned.as_bytes())
        .or_else(|_| general_purpose::STANDARD.decode(padded.as_bytes()))
        .or_else(|_| general_purpose::URL_SAFE.decode(cleaned.as_bytes()))
        .or_else(|_| general_purpose::URL_SAFE.decode(padded.as_bytes()))
        .or_else(|_| general_purpose::URL_SAFE_NO_PAD.decode(cleaned.as_bytes()));
    let bytes = decoded.ok()?;
    String::from_utf8(bytes).ok()
}

fn pad_base64(s: &str) -> String {
    let rem = s.len() % 4;
    if rem == 0 {
        s.to_string()
    } else {
        format!("{}{}", s, "=".repeat(4 - rem))
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    fn b64(s: &str) -> String {
        general_purpose::STANDARD.encode(s)
    }

    #[test]
    fn non_happ_input_passes_through() {
        let r = prepare_url("vless://uuid@1.2.3.4:443?security=tls#x").unwrap();
        assert!(matches!(r, HappResolved::Passthrough));
        let r = prepare_url("https://sub.example.com/u").unwrap();
        assert!(matches!(r, HappResolved::Passthrough));
    }

    #[test]
    fn encrypted_family_is_refused_with_guidance() {
        for scheme in ["crypt2", "crypt3", "crypt4", "crypt5"] {
            let link = format!("happ://{}/{}", scheme, b64("whatever"));
            let err = prepare_url(&link).unwrap_err();
            assert!(err.contains("RSA"), "scheme {}: {}", scheme, err);
        }
    }

    #[test]
    fn base64_wrapped_proxy_link_is_unwrapped() {
        let inner = "vless://uuid@1.2.3.4:443?security=tls&sni=a.com#srv";
        let link = format!("happ://add/{}", b64(inner));
        match prepare_url(&link).unwrap() {
            HappResolved::Body(b) => assert!(b.starts_with("vless://")),
            other => panic!("expected Body, got {:?}", std::mem::discriminant(&other)),
        }
    }

    #[test]
    fn percent_encoded_subscription_url_is_resolved() {
        let inner = "https://sub.example.com/u?key=1";
        let enc = urlencoding::encode(inner);
        let link = format!("happ://add/{}", enc);
        match prepare_url(&link).unwrap() {
            HappResolved::Url(u) => assert_eq!(u, inner),
            other => panic!("expected Url, got {:?}", std::mem::discriminant(&other)),
        }
    }

    #[test]
    fn raw_proxy_payload_is_recognized_without_encoding() {
        let link = "happ://add/vless://uuid@1.2.3.4:443?security=tls#srv";
        match prepare_url(link).unwrap() {
            HappResolved::Body(b) => assert!(b.starts_with("vless://")),
            other => panic!("expected Body, got {:?}", std::mem::discriminant(&other)),
        }
    }

    #[test]
    fn body_unwrap_rewrites_happ_lines_and_keeps_plain_ones() {
        let body = format!(
            "vless://a@1.1.1.1:1#a\n{}\nvless://b@2.2.2.2:2#b\n",
            format_args!("happ://add/{}", b64("vless://c@3.3.3.3:3#c"))
        );
        let out = unwrap_body(&body).unwrap();
        assert!(out.contains("vless://a@1.1.1.1:1#a"));
        assert!(out.contains("vless://b@2.2.2.2:2#b"));
        assert!(out.contains("vless://c@3.3.3.3:3#c"));
        assert!(!out.contains("happ://"));
    }

    #[test]
    fn body_without_happ_stays_untouched() {
        let body = "vless://a@1.1.1.1:1#a\n";
        assert_eq!(unwrap_body(body).unwrap(), body);
    }
}
