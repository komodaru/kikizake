#![cfg(windows)]

use windows_sys::Win32::System::PasswordManagement::{
    MSChapSrvChangePassword, MSChapSrvChangePassword2, ENCRYPTED_LM_OWF_PASSWORD, LM_OWF_PASSWORD,
    SAMPR_ENCRYPTED_USER_PASSWORD,
};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

#[test]
fn mschap_server_change_password_invalid_account_requests_execute() {
    unsafe {
        let server = wide("");
        let user = wide("kikizake-no-such-user");
        let lm = LM_OWF_PASSWORD::default();
        assert_ne!(
            MSChapSrvChangePassword(
                server.as_ptr(),
                user.as_ptr(),
                false,
                &raw const lm,
                &raw const lm,
                &raw const lm,
                &raw const lm,
            ),
            0
        );

        let encrypted = SAMPR_ENCRYPTED_USER_PASSWORD::default();
        let encrypted_lm = ENCRYPTED_LM_OWF_PASSWORD::default();
        assert_ne!(
            MSChapSrvChangePassword2(
                server.as_ptr(),
                user.as_ptr(),
                &raw const encrypted,
                &raw const encrypted_lm,
                false,
                &raw const encrypted,
                &raw const encrypted_lm,
            ),
            0
        );
    }
}
