# 관리자 메일함이 도메인 선택 뒤 말없이 생기고 메뉴 이름이 겹침

- 날짜: 2026-12-12

## 문제
사이드바에서 도메인을 고른 뒤 메일함을 열면 관리자 계정의 메일함이 확인 없이 만들어졌다. 메일함을 처음 연 도메인 한 곳에 고정되었고, 감사 로그에도 남지 않았다. 사이드바 상위 메뉴 이름이 "받은편지함"으로 바뀌어 하위 항목 "받은편지함"과 겹쳤다. 도메인 계정 목록에는 관리자 메일함이 주소가 아니라 로그인 이름 `admin`으로 표시되었다.

## 원인
- `openPersonalMailbox`가 관리자에게 메일함이 없으면 고른 도메인으로 `POST /api/mail/mailbox`를 바로 불렀다.
- `ensure_personal_mailbox`가 계정을 만든 뒤 `record_change`를 부르지 않았다.
- 상위 메뉴의 문구 키가 `folderInbox`였다.
- `account_directory`가 메일 주소 대신 `principals.login`을 읽었다.

## 수정
| 파일 | 줄 | 내용 |
|---|---|---|
| `crates/core/src/directory.rs` | 145-158 | 메일함 생성을 도메인 관리 권한으로 확인하고 `AccountCreated`를 감사 로그에 남김 |
| `crates/storage/src/records.rs` | 393-400 | 계정 목록 주소를 `local@domain`으로 읽음 |
| `frontend/src/App.svelte` | 472 | 상위 메뉴 문구를 `mailbox`(메일함)로 되돌림 |
| `frontend/src/App.svelte` | 522-530 | 메일함 생성을 `createPersonalMailbox`로 분리해 단추를 눌렀을 때만 부름 |
| `frontend/src/App.svelte` | 902-908 | 메일함이 없을 때 안내와 "admin@도메인 메일함 만들기" 단추를 보여 줌 |
| `frontend/src/design/shell.css` | - | `.personal-mailbox` 배치 |
| `frontend/src/locales/*.json` | - | `personalMailboxHelp`, `personalMailboxCreate`, `personalMailboxPickDomain` 추가 |

## 확인
- `cargo test -p rmail-storage -p rmail-core -p rmail-web` 통과.
- `npm run check` 오류 0건, `npm test` 24개 통과.
- 개발 서버에서 도메인 선택 → 메일함 → 받은편지함 순서와 계정 목록 주소 표시를 확인함.
- 메일함이 없는 관리자의 만들기 화면은 화면으로 확인하지 못함.
