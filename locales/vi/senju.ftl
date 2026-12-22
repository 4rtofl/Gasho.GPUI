# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Xem
senju-level-operate = Điều khiển
senju-level-use = Sử dụng
senju-level-view-note = Chụp màn hình và phóng to để xem
senju-level-operate-note = Nhấp, gõ, cuộn, v.v. (gồm cả xem)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Quyền dùng màn hình
senju-ask-view = Xem màn hình của { $device }
senju-ask-operate = Điều khiển màn hình của { $device }
senju-ask-use = Sử dụng màn hình của { $device }
senju-ask-operate-note = Điều khiển bao gồm cả xem.
senju-ask-held = “{ $session }” hiện đang điều khiển. Nếu bạn chuyển quyền điều khiển sang phiên này, phiên kia sẽ mất quyền.
senju-answer-once = Chỉ lần này
senju-answer-once-tip = Chỉ cho phép lần này
senju-answer-session = Trong phiên này
senju-answer-session-view-tip = Xem màn hình cho đến khi phiên này kết thúc
senju-answer-session-operate-tip = Điều khiển màn hình cho đến khi phiên này kết thúc
senju-answer-session-use-tip = Sử dụng màn hình cho đến khi phiên này kết thúc
senju-answer-move = Chuyển sang phiên này
senju-answer-move-tip = Chuyển quyền điều khiển sang phiên này
senju-ask-refuse = Từ chối
senju-ask-refuse-tip = Từ chối và không hỏi lại trong phiên này. { $agent } sẽ nhận được nội dung bạn viết kèm.

## What a session is allowed, on its card on the home

senju-revoke = Thu hồi
senju-grant = Cho dùng màn hình
senju-not-revoked = Không thể thu hồi.
senju-connection-lost = Đã mất kết nối nên không rõ kết quả.

## The dialog that allows a session a screen

senju-grant-heading = Cho dùng màn hình
senju-grant-note = Cho phiên này dùng màn hình của thiết bị bạn chọn cho đến khi phiên kết thúc. Bạn có thể thu hồi bất cứ lúc nào trên thẻ của phiên.
senju-grant-device = Thiết bị
senju-grant-no-device = Không có thiết bị nào có Senju.
senju-grant-device-off = Thiết bị đang đặt là “{ $policy }”
senju-grant-level = Được phép làm gì
senju-grant-moves = “{ $session }” hiện đang điều khiển. Nếu bạn cho phép, quyền điều khiển sẽ chuyển sang phiên này.
senju-grant-confirm = Cho phép
senju-grant-move = Chuyển từ { $session }
senju-not-granted = Không thể cho phép.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Đã dừng
senju-needs-human = Cần bạn thao tác trên thiết bị
senju-stopped-note = Công tắc dừng đang bật. Mọi lần gọi công cụ màn hình đều bị từ chối và các quyền đã cho không còn hiệu lực.
senju-operator = Phiên đang điều khiển: { $session }
senju-policy-heading = Quyền dành cho các phiên
senju-policy-off = Không cho phép
senju-policy-off-note = Không phiên nào được dùng, và cũng không phiên nào hỏi
senju-policy-ask = Luôn hỏi
senju-policy-ask-note = Hỏi trong từng phiên, cả khi xem lẫn khi điều khiển
senju-policy-view = Cho phép xem
senju-policy-view-note = Cho phép xem mà không hỏi, chỉ hỏi khi điều khiển
senju-policy-operate = Cho phép điều khiển
senju-policy-operate-note = Cho phép cả xem lẫn điều khiển mà không hỏi
