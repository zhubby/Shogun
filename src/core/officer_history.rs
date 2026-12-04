use std::collections::BTreeMap;

use crate::game::{OfficerHistory, OfficerId, SqliteHistoricalCatalog};

use super::runtime::{CoreAsyncEvents, CoreAsyncRuntime};

#[derive(Default)]
pub(super) enum OfficerHistoryState {
    #[default]
    Unloaded,
    Loading,
    Ready(BTreeMap<OfficerId, OfficerHistory>),
    Failed,
}

#[derive(Default)]
pub(super) struct OfficerHistoryCache {
    state: OfficerHistoryState,
    events: CoreAsyncEvents<OfficerHistoryState>,
}

impl OfficerHistoryCache {
    pub(super) fn request(&mut self, runtime: &CoreAsyncRuntime) {
        self.state = OfficerHistoryState::Loading;
        std::mem::drop(runtime.spawn_event_task(&self.events, async {
            match tokio::task::spawn_blocking(|| {
                SqliteHistoricalCatalog::open(SqliteHistoricalCatalog::default_path())?
                    .officer_histories()
            })
            .await
            {
                Ok(Ok(histories)) => OfficerHistoryState::Ready(histories),
                Ok(Err(error)) => {
                    bevy::log::warn!("读取武将历史履历失败：{error}");
                    OfficerHistoryState::Failed
                }
                Err(error) => {
                    bevy::log::warn!("读取武将历史履历的任务退出：{error}");
                    OfficerHistoryState::Failed
                }
            }
        }));
    }

    pub(super) fn state(&mut self) -> &OfficerHistoryState {
        if let Some(state) = self.events.drain().into_iter().last() {
            self.state = state;
        }
        &self.state
    }
}
