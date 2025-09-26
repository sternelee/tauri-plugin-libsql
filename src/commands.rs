use tauri::{command, AppHandle, Runtime};

use crate::models::*;
use crate::TursoExt;
use crate::Result;

#[command]
pub(crate) async fn ping<R: Runtime>(
    app: AppHandle<R>,
    payload: PingRequest,
) -> Result<PingResponse> {
    app.turso().ping(payload)
}

#[command]
pub(crate) async fn connect<R: Runtime>(
    app: AppHandle<R>,
    options: ConnectOptions,
) -> Result<ConnectionId> {
    let id = app.turso().connect(options).await?;
    Ok(ConnectionId(id))
}

#[command]
pub(crate) async fn execute<R: Runtime>(app: AppHandle<R>, options: ExecuteOptions) -> Result<u64> {
    app.turso().execute(options).await
}

#[command]
pub(crate) async fn query<R: Runtime>(
    app: AppHandle<R>,
    options: QueryOptions,
) -> Result<QueryResult> {
    app.turso().query(options).await
}

#[command]
pub(crate) async fn sync<R: Runtime>(app: AppHandle<R>, options: SyncOptions) -> Result<()> {
    app.turso().sync(options).await
}

#[command]
pub(crate) async fn close<R: Runtime>(app: AppHandle<R>, options: CloseOptions) -> Result<()> {
    app.turso().close(options).await
}
