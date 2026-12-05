use std::ffi::c_void;

#[repr(C)]
pub struct Metadata {
    pub name: *const u8,
    pub name_len: usize,
    pub version: *const u8,
    pub version_len: usize,
    pub authors: *const u8,
    pub authors_len: usize,
    pub description: *const u8,
    pub description_len: usize,
}

// Metadata points at immutable, static byte strings.
unsafe impl Sync for Metadata {}

pub type CommandCallback = unsafe extern "C" fn(
    *const c_void,
    *const u8,
    usize,
    *const u8,
    usize,
    *const u8,
    usize,
    u8,
    *const u8,
    usize,
) -> u8;

#[repr(C)]
pub struct Callbacks {
    pub on_player_join: Option<
        extern "C" fn(
            player: *const c_void,
            name: *const u8,
            name_len: usize,
            uuid: *const u8,
            uuid_len: usize,
            ip: *const u8,
            ip_len: usize,
            online_mode: u8,
            op_level: u8,
        ),
    >,
    pub on_player_leave: Option<extern "C" fn(*const u8, usize)>,
    pub on_player_move: Option<extern "C" fn(*const u8, usize) -> u8>,
    pub on_player_chat: Option<extern "C" fn(*const c_void, *const u8, usize) -> u8>,
    pub on_player_command: Option<CommandCallback>,
}

pub type SendMessage = extern "C" fn(*const c_void, *const u8, usize, u8);

#[repr(C)]
pub struct HostApi {
    pub ctx: *const c_void,
    pub get_data_folder: extern "C" fn(*const c_void, *mut u8, usize) -> usize,
    pub send_title: extern "C" fn(*const c_void, *const u8, usize, *const u8, usize, i32),
    pub send_message: SendMessage,
    pub kick_player: extern "C" fn(*const c_void, *const u8, usize),
    pub kick_player_by_uuid: extern "C" fn(*const c_void, *const u8, usize, *const u8, usize),
    pub register_callbacks: extern "C" fn(*const c_void, Callbacks),
    pub get_player_locale: extern "C" fn(*const c_void, *mut u8, usize) -> usize,
    pub log_message: extern "C" fn(*const c_void, u8, *const u8, usize),
    pub register_command:
        extern "C" fn(*const c_void, *const u8, usize, *const u8, usize, *const u8, usize, u8),
}
