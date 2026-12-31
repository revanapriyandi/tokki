//! Mencoba alamat IPv4 lebih dulu. Di jaringan yang IPv6-nya putus, mencoba IPv6 dulu menghabiskan seluruh batas
//! waktunya. Di jaringan tanpa IPv4, percobaan pertamanya langsung gagal dan IPv6 yang dipakai.

use ureq::config::Config;
use ureq::http::Uri;
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{DefaultConnector, NextTimeout};
use ureq::{Agent, Error};

#[derive(Debug, Default)]
struct Ipv4First(DefaultResolver);

impl Resolver for Ipv4First {
    fn resolve(
        &self,
        uri: &Uri,
        config: &Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, Error> {
        let mut found = self.0.resolve(uri, config, timeout)?;
        found.sort_by_key(|address| address.is_ipv6());
        Ok(found)
    }
}

/// Dipakai semua permintaan Tokki, supaya urutan alamatnya sama.
pub fn agent(config: Config) -> Agent {
    Agent::with_parts(config, DefaultConnector::default(), Ipv4First::default())
}
