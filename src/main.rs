use std::collections::BTreeMap;
use zellij_tile::prelude::*;

#[derive(Default)]
struct DetachPlugin;

#[cfg(target_family = "wasm")]
register_plugin!(DetachPlugin);

#[cfg(target_family = "wasm")]
impl ZellijPlugin for DetachPlugin {
    fn load(&mut self, _configuration: BTreeMap<String, String>) {
        request_permission(&[
            PermissionType::ChangeApplicationState,
            PermissionType::ReadCliPipes,
        ]);
    }

    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        if let (PipeSource::Cli(_), Some("detach")) =
            (pipe_message.source, pipe_message.payload.as_deref())
        {
            detach();
        }

        false
    }
}
