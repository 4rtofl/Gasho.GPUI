<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集：韓国語

[用語集](../glossary.md)の語の、韓国語での訳です。語の意味は、そちらにあります。

## 決まり

- 説明・エラー・確認は 합니다 体で書く。利用者に頼む文は「…하세요」、確認の質問は「…하시겠습니까?」にする
- ボタン・見出し・状態・メニューは、名詞形で短く書く（보내기・삭제・작업 중）。進行中は「… 중」、終わったことは「…됨」か名詞で止める
- 「できません」は「…할 수 없습니다」、「できませんでした」は「…하지 못했습니다」
- 引用符は ‘ ’。かっこの前に空白を入れない（작업 서버(오프라인)）。範囲は半角の「~」（1~60자）。並べるときは「, 」か「 · 」
- 数で形は変わらない。数を数える語は、数字の後に空白を入れずに書く（세션 3개、서버 2대、호출 5회、100자、3번째 턴）
- 差し込みの後の助詞は、終わりの音が決まらないので「을(를)」「이(가)」「은(는)」「(으)로」と書く。先に、助詞の要らない言い方（「에서」「의」「:」を使うか、「{ $version } 버전으로」のように後ろに名詞を置く）を考える
- 訳さない語の助詞は、読みに合わせる：worktree를・gasho-daemon을・gasho-hub를・Claude Code가・Effort를・PR을・Reaction을・Gasho로
- 文の終わりの「.」は、英語にあるものだけに付ける
- 「줄바꿈」（改行・折り返し）は、空白を入れずに書く

## 用語

| 英語 | 韓国語 | 注 |
| --- | --- | --- |
| working server | 작업 서버 | Gasho 서버 と区別する。「서버」だけにしない |
| Gasho server | Gasho 서버 | |
| device | 기기 | 「この端末」は 이 기기。文字の画面は 터미널 |
| terminal | 터미널 | |
| machine | 머신 | サーバーが動くコンピューター。기기 と区別する |
| register this device | 이 기기 등록 | |
| register | 등록 | 端末・working server・API 接続に使う。リポジトリは 추가 |
| registration code | 등록 코드 | コードを出すのは 발급 |
| unregister | 등록 해제 | 취소（Cancel）と区別する |
| update | 업데이트 | |
| revert | 되돌리기 | 版を戻すときだけ |
| offline | 오프라인 | |
| repository | 저장소 | |
| add a repository | 저장소 추가 | |
| remove | 제거 | 一覧から除く。フォルダーは残る |
| delete | 삭제 | フォルダーやデータが消える |
| worktree | worktree | 助詞は母音の後の形（worktree를・worktree가） |
| branch | 브랜치 | |
| folder | 폴더 | |
| viewer | 뷰어 | |
| trust | 신뢰 | |
| clone | 복제 | コマンド（gh repo clone）は訳さない |
| commit | 커밋 | |
| push | 푸시 | |
| heading | 섹션 | サイドバーで worktree を分けるもの。返答の見出しは 제목 |
| your own statuses | 직접 정한 상태 | |
| location | 위치 | |
| session | 세션 | |
| start | 시작 | |
| reopen | 다시 열기 | |
| pause | 일시 중지 | |
| resume | 재개 | 「再開中」は 재개 중 |
| fork | 포크 | |
| conversation | 대화 | |
| past conversations | 지난 대화 | |
| chat | 채팅 | Just Chat の会話だけ |
| prompt | 프롬프트 | |
| message | 메시지 | |
| reply | 응답 | エージェントの答え。利用者が質問に答えるのは 답변 |
| answer | 답변 | |
| turn | 턴 | 見出しでは「턴 3」、文の中では「3번째 턴」 |
| message box | 입력창 | |
| attachment | 첨부 파일 | |
| attach | 첨부 | |
| schedule | 예약 | |
| agent | 에이전트 | |
| subagent | 서브에이전트 | |
| tool | 도구 | |
| tool call | 도구 호출 | |
| skill | 스킬 | |
| message along the way | 중간 메시지 | |
| steps | 단계 | |
| running in the background | 백그라운드에서 실행 중 | |
| the official app | 공식 앱 | |
| waiting for you | 확인 대기 | 狭い所の Waiting も同じ。文では「확인을 기다리는 중」 |
| ready for input | 입력 대기 | |
| working | 작업 중 | |
| done | 완료 | |
| idle | 유휴 | セッションの状態。대기 は 확인 대기・입력 대기 と紛れるので使わない |
| unknown | 알 수 없음 | |
| permission request | 권한 요청 | |
| allow | 허용 | |
| deny | 거부 | |
| question | 질문 | |
| plan | 계획 | |
| approve | 승인 | |
| view | 보기 | |
| control | 제어 | |
| interrupted | 중단됨 | |
| interrupt | 중단 | 返答を止める。stop は 중지、pause は 일시 중지 |
| account | 계정 | |
| log in | 로그인 | |
| log out | 로그아웃 | |
| login | 로그인 | |
| logout | 로그아웃 | |
| switch | 전환 | アカウントやモデルを替える |
| plan（契約） | 요금제 | Claude.ai などの契約。作業の計画は 계획 |
| usage | 사용량 | |
| limit | 한도 | |
| weekly limit | 주간 한도 | |
| model | 모델 | |
| API connection | API 연결 | |
| Home | 홈 | |
| Settings | 설정 | |
| Devices | 기기 | 画面の名前として文に書くときは ‘기기’ 화면 |
| Plugins | 플러그인 | |
| sidebar | 사이드바 | |
| footer | 푸터 | |
| tab | 탭 | |
| notification | 알림 | |
| log | 로그 | |
| plugin | 플러그인 | |
| automation | 자동화 | |
| draft | 초안 | |
| paused | 일시 중지됨 | |
| install | 설치 | |
| enable | 활성화 | |
| disable | 비활성화 | |
| on | 켬 | 設定の値。状態は 켜짐 |
| off | 끔 | 設定の値。状態は 꺼짐 |
| More tools | 기타 도구 | |
| actions | 동작 | 利用者がした操作の一覧（Recent actions）は 최근 활동 |
| default | 기본값 | 名詞の前とかっこの中では 기본（기본 계정） |
| Reset to default | 기본값으로 재설정 | 使用量の上限の Reset は 초기화 |
| filter | 필터 | |
| sort | 정렬 | |
| reorder | 순서 변경 | |
| pin | 고정 | |
| unpin | 고정 해제 | |
| Cancel | 취소 | |
| Undo | 실행 취소 | |
| Copy | 복사 | |
| Send | 보내기 | |
| orchestration | 오케스트레이션 | |
| orchestrator | 오케스트레이터 | |
| role | 역할 | |
| candidate | 후보 | |
| hand over | 인계 | 受け取るモデルが主語のときは「이어받다」 |
| built-in | 내장 | 「내장 설정」「내장 기본값」と書く。「기본 제공」は 기본값（default）と紛れるので使わない |
