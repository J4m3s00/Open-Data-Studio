use actix_governor::{
    Governor, GovernorConfigBuilder, PeerIpKeyExtractor,
    governor::{clock::QuantaInstant, middleware::NoOpMiddleware},
};

/// Rate limiter for login endpoint: 5 attempts per minute per IP
pub fn login_rate_limiter() -> Governor<PeerIpKeyExtractor, NoOpMiddleware<QuantaInstant>> {
    Governor::new(
        &GovernorConfigBuilder::default()
            .requests_per_minute(5)
            .burst_size(5)
            .finish()
            .unwrap(),
    )
}

/// Rate limiter for registration endpoint: 3 attempts per minute per IP
pub fn register_rate_limiter() -> Governor<PeerIpKeyExtractor, NoOpMiddleware<QuantaInstant>> {
    Governor::new(
        &GovernorConfigBuilder::default()
            .requests_per_minute(3)
            .burst_size(3)
            .finish()
            .unwrap(),
    )
}

/// Rate limiter for refresh endpoint: 10 attempts per minute per IP
pub fn refresh_rate_limiter() -> Governor<PeerIpKeyExtractor, NoOpMiddleware<QuantaInstant>> {
    Governor::new(
        &GovernorConfigBuilder::default()
            .requests_per_minute(10)
            .burst_size(10)
            .finish()
            .unwrap(),
    )
}
