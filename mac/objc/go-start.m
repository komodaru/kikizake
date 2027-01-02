// Go で作られた実行ファイルが起動で呼ぶ関数 (fork の前にライブラリを起こすためで、答えは使わない)。
#include <notify.h>
#include <stdio.h>
#include <xpc/xpc.h>

int main(void) {
    printf("valid %d %d %d\n", notify_is_valid_token(0), notify_is_valid_token(-1), notify_is_valid_token(12345));
    int token = 0;
    uint32_t status = notify_register_check("com.example.kikizake.none", &token);
    printf("registered %u token nonzero %d valid %d\n", status, token != 0, notify_is_valid_token(token));
    xpc_object_t date = xpc_date_create_from_current();
    xpc_object_t again = xpc_date_create_from_current();
    printf("date nonzero %d distinct %d\n", date != NULL, date != again);
    return 0;
}
