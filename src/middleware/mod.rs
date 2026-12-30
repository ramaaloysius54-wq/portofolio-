use crate::{AppState, handlers::error};
use axum::{
    extract::{ConnectInfo, Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::Next,
    response::Response,
};
use ipnet::IpNet;
use std::{
    collections::HashMap,
    net::{IpAddr, SocketAddr},
    sync::{Mutex, atomic::Ordering},
    time::{Duration, Instant},
};

const WINDOW: Duration = Duration::from_secs(600);
const MAX_PEERS: usize = 4096;
const MAX_ATTEMPTS: u8 = 5;

#[derive(Default)]
pub struct Throttle(Mutex<HashMap<IpAddr, (Instant, u8)>>);

impl Throttle {
    fn allow(&self, ip: IpAddr, now: Instant) -> Result<(), u64> {
        let mut peers = self.0.lock().map_err(|_| 60u64)?;
        peers.retain(|_, (started, _)| now.duration_since(*started) < WINDOW);
        if peers.len() >= MAX_PEERS && !peers.contains_key(&ip) {
            return Err(60);
        }
        let (started, count) = peers.entry(ip).or_insert((now, 0));
        if *count >= MAX_ATTEMPTS {
            return Err(WINDOW
                .saturating_sub(now.duration_since(*started))
                .as_secs()
                + 1);
        }
        *count += 1;
        Ok(())
    }
}

// Only peel a forwarded chain sent by a configured reverse proxy.
fn origin(peer: IpAddr, xff: Option<&str>, trusted: &[IpNet]) -> IpAddr {
    let mut ip = peer.to_canonical();
    if let Some(chain) = xff {
        for segment in chain.rsplit(',').take(16) {
            if !trusted.iter().any(|net| net.contains(&ip)) {
                break;
            }
            let Ok(next) = segment.trim().parse::<IpAddr>() else {
                return peer;
            };
            ip = next.to_canonical();
        }
    }
    ip
}

pub async fn limit(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    req: Request,
    next: Next,
) -> Response {
    let forwarded = req
        .headers()
        .get("x-forwarded-for")
        .and_then(|s| s.to_str().ok());
    let ip = origin(peer.ip(), forwarded, &state.trusted);
    if let Err(wait) = state.limiter.allow(ip, Instant::now()) {
        let mut response = error(
            StatusCode::TOO_MANY_REQUESTS,
            "Terlalu banyak percobaan. Coba lagi setelah jeda.",
        );
        response
            .headers_mut()
            .insert(header::RETRY_AFTER, HeaderValue::from(wait));
        return response;
    }
    next.run(req).await
}

pub async fn common(State(state): State<AppState>, req: Request, next: Next) -> Response {
    state.requests.fetch_add(1, Ordering::Relaxed);
    let mut response = next.run(req).await;
    let h = response.headers_mut();
    h.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    h.insert("x-frame-options", HeaderValue::from_static("DENY"));
    h.insert(
        "referrer-policy",
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    h.insert(
        "permissions-policy",
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    h.insert("content-security-policy", HeaderValue::from_static(
        "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; frame-ancestors 'none'; form-action 'self'; base-uri 'none'; object-src 'none'"
    ));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forwarding_needs_a_trusted_hop() {
        let peer = "192.0.2.8".parse().unwrap();
        let spoof = Some("203.0.113.10, 198.51.100.14");
        assert_eq!(origin(peer, spoof, &[]), peer);
        assert_eq!(
            origin(peer, spoof, &["192.0.2.8/32".parse().unwrap()]).to_string(),
            "198.51.100.14"
        );
    }
    #[test]
    fn budget_recovers() {
        let guard = Throttle::default();
        let then = Instant::now();
        let ip = "192.0.2.3".parse().unwrap();
        for _ in 0..MAX_ATTEMPTS {
            assert!(guard.allow(ip, then).is_ok());
        }
        assert!(guard.allow(ip, then).is_err());
        assert!(guard.allow(ip, then + WINDOW).is_ok());
    }

    #[test]
    fn throttle_isolated_per_address_until_window_ends() {
        let limit = Throttle::default();
        let start = Instant::now();
        let a = "192.0.2.1".parse().unwrap();
        let b = "192.0.2.2".parse().unwrap();
        for _ in 0..MAX_ATTEMPTS {
            assert_eq!(limit.allow(a, start), Ok(()));
        }
        let before = start + WINDOW - Duration::from_millis(1);
        assert_eq!(limit.allow(a, before), Err(1));
        assert_eq!(limit.allow(b, before), Ok(()));
        assert_eq!(limit.allow(a, start + WINDOW), Ok(()));
    }

    #[test]
    fn selects_nearest_untrusted_address_in_forwarded_chain() {
        let peer = "192.0.2.10".parse().unwrap();
        let proxies = ["192.0.2.0/24".parse().unwrap()];
        let chain = Some("203.0.113.9, 198.51.100.7, 192.0.2.12");
        assert_eq!(origin(peer, chain, &proxies).to_string(), "198.51.100.7");
        assert_eq!(origin(peer, Some("203.0.113.9, invalid"), &proxies), peer);
    }
}
