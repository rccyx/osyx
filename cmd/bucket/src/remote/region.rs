use super::{Error, Remote, error::RegionSnafu};
use aws_sdk_s3::{Client, config::Region, types::Bucket};
use snafu::ResultExt;

#[cfg(test)]
#[path = "../../tests/unit/region.rs"]
mod tests;

impl Remote {
    pub async fn bucket(&self, name: &str) -> Result<Client, Error> {
        if self._custom_endpoint {
            return Ok(self.client.clone());
        }
        let cached = self._regions.lock().await.get(name).cloned();
        if let Some(client) = cached {
            return Ok(client);
        }
        let client = self._discover(name).await?.map_or_else(
            || self.client.clone(),
            |region| self._regional_client(region),
        );
        self._regions
            .lock()
            .await
            .insert(name.into(), client.clone());
        Ok(client)
    }

    pub(super) async fn remember_region(&self, bucket: &Bucket) {
        if self._custom_endpoint {
            return;
        }
        if let (Some(name), Some(region)) =
            (bucket.name(), bucket.bucket_region())
        {
            self._regions.lock().await.insert(
                name.into(),
                self._regional_client(region.into()),
            );
        }
    }

    async fn _discover(
        &self,
        name: &str,
    ) -> Result<Option<String>, Error> {
        let error =
            match self.client.head_bucket().bucket(name).send().await
            {
                Ok(output) => {
                    return Ok(output
                        .bucket_region()
                        .map(str::to_owned));
                }
                Err(error) => error,
            };
        // a wrong-region or forbidden answer still names the bucket's region
        let header = error
            .raw_response()
            .and_then(|response| {
                response.headers().get("x-amz-bucket-region")
            })
            .map(str::to_owned);
        if header.is_some() {
            return Ok(header);
        }
        Err(error).context(RegionSnafu { name })
    }

    fn _regional_client(&self, region: String) -> Client {
        Client::from_conf(
            self.client
                .config()
                .to_builder()
                .region(Region::new(region))
                .build(),
        )
    }
}
