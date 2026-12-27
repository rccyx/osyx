use aws_config::BehaviorVersion;
use aws_sdk_s3::{
    Client,
    config::{Region, retry::RetryConfig},
};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::Mutex;

pub use deletion::{Deletion, Target};
pub use error::Error;
pub use listing::{Entry, Listing, Location, Page};

mod buckets;
mod deletion;
mod error;
mod listing;
mod region;

#[derive(Clone)]
pub struct Remote {
    pub client: Client,
    pub label: String,
    _r2: bool,
    _custom_endpoint: bool,
    _regions: Arc<Mutex<HashMap<String, Client>>>,
}

pub struct Connection {
    pub profile: Option<String>,
    pub region: Option<String>,
    pub endpoint: Option<String>,
}

pub struct Endpoint {
    pub label: String,
    pub url: Option<String>,
}

impl Remote {
    pub fn new(client: Client, endpoint: Endpoint) -> Self {
        let r2 = endpoint.url.as_deref().is_some_and(_is_r2);
        Self {
            client,
            label: endpoint.label,
            _r2: r2,
            _custom_endpoint: endpoint.url.is_some(),
            _regions: Arc::default(),
        }
    }

    pub async fn connect(connection: Connection) -> Self {
        let r2 = connection.endpoint.as_deref().is_some_and(_is_r2);
        let mut loader =
            aws_config::defaults(BehaviorVersion::latest())
                .retry_config(
                    RetryConfig::standard().with_max_attempts(4),
                );
        if let Some(profile) = &connection.profile {
            loader = loader.profile_name(profile);
        }
        // R2 only accepts its own "auto" region
        if let Some(region) = connection.region {
            loader = loader.region(Region::new(region));
        } else if r2 {
            loader = loader.region(Region::new("auto"));
        }
        let config = loader.load().await;
        let region = config
            .region()
            .cloned()
            .unwrap_or_else(|| Region::new("us-east-1"));
        let mut builder =
            aws_sdk_s3::config::Builder::from(&config).region(region);
        if let Some(endpoint) = &connection.endpoint {
            builder = builder.endpoint_url(endpoint);
        }
        let label = format!(
            "{} · {}",
            connection.profile.as_deref().unwrap_or("default"),
            connection.endpoint.as_deref().unwrap_or("AWS S3")
        );
        let url = connection
            .endpoint
            .or_else(|| config.endpoint_url().map(str::to_owned));
        Self::new(
            Client::from_conf(builder.build()),
            Endpoint { label, url },
        )
    }
}

fn _is_r2(endpoint: &str) -> bool {
    endpoint
        .split("://")
        .nth(1)
        .and_then(|rest| rest.split('/').next())
        .is_some_and(|host| {
            host.ends_with(".r2.cloudflarestorage.com")
        })
}
