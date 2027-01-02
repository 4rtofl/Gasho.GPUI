<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集：ベトナム語

[用語集](../glossary.md)の語の、ベトナム語での訳です。語の意味は、そちらにあります。

## 決まり

- 利用者は bạn と呼ぶ。してほしいことは「Hãy ＋ 動詞」で書き、vui lòng は付けない
- ボタンとメニューは動詞だけで書く（Lưu、Gửi、Xóa）。進行中は「Đang …」、終わったことは「Đã …」、できなかったことは「Không thể …」にする
- 引用符は “ ”。画面・ボタン・メニューの名前を文の中で書くときは “ ” で囲む（màn hình “Thiết bị”）
- 声調記号は xóa、hủy、tùy の位置に置く（hoá、huỷ、tuỳ にしない）
- 文の始めだけを大文字にする。見出しの語の頭をすべて大文字にしない
- 名詞は数で形が変わらないので、数の形（`{ $count -> … }`）は使わない。複数の những・các は、意味に要るときだけ付ける
- どのくらい前か（vừa xong、5 phút trước）が動詞の後ろに来る文は、「Kiểm tra gần nhất: { $ago }」のようにコロンの後ろに置く。vừa xong が動詞に直接続かないようにする
- worktree・commit・push・clone・merge・fork・review・prompt・agent・token・plugin・tab・terminal は、開発者がふだん使う英語のまま書く。語尾の s は付けない
- つながっている状態は「đã kết nối」と書く。「đang kết nối」は接続中（つなごうとしている途中）の意味になる
- 「任意」は (tùy chọn) と書く

## 用語

| 英語 | ベトナム語 | 注 |
| --- | --- | --- |
| working server | máy chủ làm việc | máy chủ だけにしない。Reactions のカードの狭い欄だけは Chạy trên（どこで動くか） |
| Gasho server | máy chủ Gasho | |
| device | thiết bị | terminal を thiết bị đầu cuối と訳さない（device と紛れる） |
| terminal | terminal | |
| register this device | đăng ký thiết bị này | |
| registration code | mã đăng ký | |
| unregister | hủy đăng ký | |
| update | cập nhật | |
| revert | hoàn nguyên | 版を戻す。画面を戻る Quay lại と分ける |
| offline | ngoại tuyến | |
| repository | kho lưu trữ | kho だけにしない |
| add a repository | thêm kho lưu trữ | |
| remove | gỡ | 一覧から除く。ファイルは残る |
| delete | xóa | 消える。gỡ と使い分ける |
| worktree | worktree | 複数も同じ形 |
| branch | nhánh | |
| folder | thư mục | |
| viewer | trình xem | |
| trust | tin cậy | |
| heading | đề mục | 題（title）の tiêu đề と分ける |
| your own statuses | trạng thái tự đặt | |
| location | vị trí | |
| session | phiên | |
| start | bắt đầu | 機械やプログラムの再起動は khởi động lại |
| reopen | mở lại | |
| pause | tạm dừng | |
| resume | tiếp tục | |
| fork | fork | phân nhánh にしない（branch と紛れる） |
| conversation | cuộc trò chuyện | |
| past conversations | cuộc trò chuyện trước đây | |
| chat | đoạn chat | Just Chat の会話だけ |
| prompt | prompt | câu lệnh（コマンド）・yêu cầu（確認）と訳さない |
| message | tin nhắn | |
| reply | phản hồi | エージェントの答え。サーバーの応答も phản hồi。利用者が質問に答えるのは trả lời |
| turn | lượt | 番号は Lượt { $turn }。回数の「回」は lần |
| message box | ô nhập | |
| attachment | tệp đính kèm | |
| attach | đính kèm | |
| schedule | lên lịch | |
| agent | agent | |
| subagent | subagent | |
| tool | công cụ | tool call は lần gọi công cụ |
| skill | kỹ năng | |
| message along the way | tin nhắn giữa chừng | |
| steps | các bước | 1 つは bước |
| running in the background | đang chạy trong nền | |
| the official app | ứng dụng chính thức | |
| waiting for you | đang chờ bạn | 名前や札では Chờ bạn |
| ready for input | sẵn sàng nhận prompt | |
| working | đang làm việc | |
| done | xong | GitHub の Issue の「完了」は Hoàn thành |
| unknown | không rõ | |
| permission request | yêu cầu cấp quyền | |
| allow | cho phép | |
| deny | từ chối | |
| question | câu hỏi | |
| plan | kế hoạch | |
| approve | phê duyệt | |
| view | xem | |
| control | điều khiển | |
| interrupted | đã ngắt | 利用者が止めた。タスクやセッションを止める stop は dừng |
| account | tài khoản | |
| log in | đăng nhập | |
| log out | đăng xuất | |
| login | đăng nhập | 認証の情報を指すときは thông tin đăng nhập |
| logout | đăng xuất | |
| usage | mức sử dụng | |
| limit | giới hạn | weekly limit は giới hạn tuần |
| model | mô hình | |
| API connection | kết nối API | |
| Home | Trang chủ | |
| Settings | Cài đặt | |
| Devices | Thiết bị | |
| Plugins | Plugin | |
| sidebar | thanh bên | |
| footer | chân trang | |
| tab | tab | |
| notification | thông báo | |
| log | nhật ký | |
| plugin | plugin | |
| automation | tác vụ tự động | tác vụ だけなら、バックグラウンドのタスク |
| draft | bản nháp | |
| paused | đã tạm dừng | |
| install | cài | 動詞は cài。cài đặt は「設定」に使う |
| remove (plugin) | gỡ | |
| enable | bật | |
| disable | tắt | |
| More tools | Công cụ khác | |
| default | mặc định | |
| Reset to default | Đặt lại về mặc định | |
| filter | lọc | |
| sort | sắp xếp | |
| reorder | đổi thứ tự | |
| pin | ghim | |
| unpin | bỏ ghim | |
| Cancel | Hủy | やめる（Never mind）も Hủy |
| Undo | Hoàn tác | |
| Copy | Sao chép | |
| Send | Gửi | |
| orchestration | điều phối | 見出しと機能の名前では Điều phối |
| orchestrator | agent điều phối | |
| role | vai trò | |
| candidate | ứng viên | 並び全体は danh sách ứng viên |
| hand over | bàn giao | 受け取るモデルが主語のときは tiếp nhận |
| built-in | có sẵn | 名詞の後ろに置く（cài đặt có sẵn、mặc định có sẵn） |
