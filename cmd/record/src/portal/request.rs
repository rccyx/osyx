use super::{
    ROOT, SERVICE, Values,
    error::{
        ClosedSnafu, Error, RejectedSnafu, RequestSnafu,
        ResponseSnafu, UnexpectedPathSnafu, UniqueNameSnafu,
    },
};
use futures_util::StreamExt;
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use zbus::{
    DynamicType, OwnedObjectPath, Proxy, proxy::SignalStream,
};

pub struct Portal<'a> {
    pub proxy: Proxy<'a>,
    pub stop: &'a AtomicBool,
}

pub struct Call<'a, B> {
    pub method: &'static str,
    pub token: &'static str,
    pub body: &'a B,
}

struct Pending<'a> {
    request: Proxy<'a>,
    signals: SignalStream<'a>,
    method: &'static str,
    stop: &'a AtomicBool,
}

const TICK: Duration = Duration::from_millis(100);
// the portal answers 1 when the user dismisses its dialog
const CANCELLED: u32 = 1;

impl Portal<'_> {
    // none means the request was cancelled, by the user or by a stop
    pub async fn request<B>(
        &self,
        call: &Call<'_, B>,
    ) -> Result<Option<Values>, Error>
    where
        B: serde::Serialize + DynamicType + Sync,
    {
        let Call {
            method,
            token,
            body,
        } = *call;
        let connection = self.proxy.connection();
        let name =
            connection.unique_name().context(UniqueNameSnafu)?;
        let sender =
            name.as_str().trim_start_matches(':').replace('.', "_");
        let path = format!("{ROOT}/request/{sender}/{token}");
        // subscribe before calling so a fast response can't be missed
        let request = Proxy::new(
            connection,
            SERVICE,
            path.clone(),
            "org.freedesktop.portal.Request",
        )
        .await
        .context(ResponseSnafu { method })?;
        let signals = request
            .receive_signal("Response")
            .await
            .context(ResponseSnafu { method })?;
        let returned: OwnedObjectPath = self
            .proxy
            .call(method, body)
            .await
            .context(RequestSnafu { method })?;
        ensure!(
            returned.as_str() == path,
            UnexpectedPathSnafu { method }
        );
        _response(Pending {
            request,
            signals,
            method,
            stop: self.stop,
        })
        .await
    }
}

async fn _response(
    pending: Pending<'_>,
) -> Result<Option<Values>, Error> {
    let Pending {
        request,
        mut signals,
        method,
        stop,
    } = pending;
    loop {
        if stop.load(Ordering::Relaxed) {
            // the dialog goes away with the session anyway, so a failed
            // close changes nothing
            let _closed: zbus::Result<()> =
                request.call("Close", &()).await;
            return Ok(None);
        }
        let Ok(next) =
            tokio::time::timeout(TICK, signals.next()).await
        else {
            continue;
        };
        let message = next.context(ClosedSnafu { method })?;
        let (status, values): (u32, Values) = message
            .body()
            .deserialize()
            .context(ResponseSnafu { method })?;
        if status == CANCELLED {
            stop.store(true, Ordering::Relaxed);
            return Ok(None);
        }
        ensure!(status == 0, RejectedSnafu { method, status });
        return Ok(Some(values));
    }
}
