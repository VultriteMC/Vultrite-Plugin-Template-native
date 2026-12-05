mod abi;

use abi::{Callbacks, HostApi, Metadata, SendMessage};
use std::{ffi::c_void, slice, sync::OnceLock};

const NAME: &str = "native-template";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const AUTHORS: &str = "Your name";
const DESCRIPTION: &str = "Example native plugin for Vultrite";
const COMMAND: &str = "nativeping";
const ALIAS: &str = "nping";
static SEND_MESSAGE: OnceLock<SendMessage> = OnceLock::new();

#[unsafe(no_mangle)]
pub static VULTRITE_API_VERSION: u32 = 11;

#[unsafe(no_mangle)]
pub static SERVER_METADATA: Metadata = Metadata {
    name: NAME.as_ptr(),
    name_len: NAME.len(),
    version: VERSION.as_ptr(),
    version_len: VERSION.len(),
    authors: AUTHORS.as_ptr(),
    authors_len: AUTHORS.len(),
    description: DESCRIPTION.as_ptr(),
    description_len: DESCRIPTION.len(),
};

#[unsafe(no_mangle)]
pub extern "C" fn server_plugin_init(host: HostApi) -> i32 {
    if SEND_MESSAGE.set(host.send_message).is_err() {
        return 1;
    }
    (host.register_command)(
        host.ctx,
        COMMAND.as_ptr(),
        COMMAND.len(),
        DESCRIPTION.as_ptr(),
        DESCRIPTION.len(),
        ALIAS.as_ptr(),
        ALIAS.len(),
        0,
    );
    (host.register_callbacks)(
        host.ctx,
        Callbacks {
            on_player_join: None,
            on_player_leave: None,
            on_player_move: None,
            on_player_chat: None,
            on_player_command: Some(on_command),
        },
    );
    0
}

unsafe extern "C" fn on_command(
    player: *const c_void,
    _name: *const u8,
    _name_len: usize,
    _uuid: *const u8,
    _uuid_len: usize,
    _ip: *const u8,
    _ip_len: usize,
    _op_level: u8,
    input: *const u8,
    input_len: usize,
) -> u8 {
    if input.is_null() || input_len == 0 {
        return 0;
    }
    // The host lends this buffer only for the duration of the callback.
    let bytes = unsafe { slice::from_raw_parts(input, input_len) };
    let Ok(input) = str::from_utf8(bytes) else {
        return 0;
    };
    let command = input.trim_start_matches('/').split_whitespace().next();
    if matches!(command, Some(COMMAND | ALIAS))
        && let Some(send_message) = SEND_MESSAGE.get()
    {
        let reply = "Pong from the native plugin!";
        send_message(player, reply.as_ptr(), reply.len(), 1);
        return 1;
    }
    0
}
