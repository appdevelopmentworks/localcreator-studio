# LocalCreator Studio Windows運用マニュアル

> 対象: LocalCreator Studio 0.1.0 開発プレビュー  
> 対応OS: Windows 11 64-bit  
> 対応GPU: NVIDIA CUDA  
> 最終確認: 2026-07-22

## 1. このマニュアルについて

LocalCreator Studioは、既存のComfyUIへ接続し、画像、動画、音楽、3Dモデルの生成を一つのUIから扱うローカルアプリです。現在の配布物にはComfyUI本体、カスタムノード、モデルファイル、Python環境は含まれません。利用者が所有するComfyUI環境を先に準備してください。

現在の0.1.0は開発プレビューです。主要な実生成経路は利用できますが、公開ベータ向けの復旧、診断、署名、互換性試験は未完了です。業務データは必ず別途バックアップしてください。

## 2. 現在利用できる機能

| メニュー     | 現在の生成経路                                                                            | 出力                           |
| ------------ | ----------------------------------------------------------------------------------------- | ------------------------------ |
| 画像         | Z-Image Baseから1MP正規化、x4アップスケール、0.5倍縮小、Z-Image Turbo仕上げまでを一括実行 | PNG                            |
| 動画         | LTX-2.3公式構成を基にしたT2V、I2V、IA2Vの2段階生成                                        | MP4（H.264、音声付き）         |
| 音楽         | Existing ComfyUI上のACE-Step 1.5                                                          | MP3                            |
| 3D           | Existing ComfyUI上のHunyuan3D 2.1、1枚画像から形状生成                                    | GLB                            |
| プロジェクト | 作成、選択、名前変更、複製、素材追加、アーカイブ、書き出し／読込                          | 検証付きプロジェクトフォルダー |
| キュー       | LocalCreatorジョブの状態表示、単一GPUジョブの直列実行                                     | SQLiteメタデータ               |
| ギャラリー   | 画像、動画、音楽、GLBのプレビュー、ダウンロード、削除                                     | Downloadsへのコピー            |

生成画面の最後の設定値はアプリ設定へ自動保存され、次回起動時に復元されます。モデルが移動または削除されていた場合は、モデル読込後に利用可能な候補へ切り替わります。

## 3. 動作環境

### 3.1 対応条件

- Windows 11 64-bit
- NVIDIA CUDA対応GPUと、使用GPUに適合するNVIDIAドライバー
- Microsoft Edge WebView2 Runtime
- ローカルSSDまたはNVMe SSD
- ComfyUI Desktop、ComfyUI Portable、手動導入ComfyUI、またはStability Matrix管理下のComfyUI
- ComfyUIを `127.0.0.1` または `localhost` で利用できること

Windows 10、AMD GPU、Intel GPU、macOS、Linuxは現在のMVPサポート対象外です。UIが起動しても、生成動作は保証しません。

### 3.2 暫定的な推奨スペック

各モデル、量子化方式、ComfyUIのオフロード設定により必要量が大きく変わります。次の値はLocalCreatorの運用目安であり、保証済みの最小要件ではありません。公開ベータ前にGPU別の互換性表を確定する予定です。

| 利用範囲                           |                     GPU VRAMの目安 |  システムRAM |                 空き容量の目安 |
| ---------------------------------- | ---------------------------------: | -----------: | -----------------------------: |
| 接続確認とUI評価                   |                   生成モデルに依存 |    16 GB以上 | ComfyUIとモデルを除き10 GB以上 |
| 画像中心、音楽、3D、短い動画の評価 |                16 GB以上を開始目安 |    32 GB以上 |                     100 GB以上 |
| 現在の全生成機能                   |                    24 GB以上を推奨 |    64 GB以上 |                     200 GB以上 |
| 1080p級、20から35秒のLTX動画       | 24 GB以上。32から48 GB級に余裕あり | 64から128 GB |                     250 GB以上 |

24 GB VRAMでも、長尺動画や高解像度設定ではComfyUIのモデルオフロードやタイル設定が必要になることがあります。Out of Memoryが発生する場合は、秒数、解像度、バッチ数を下げ、他のGPUアプリを終了してください。

ComfyUI Desktop本体だけでも公式案内ではおよそ15 GBの空き容量が必要です。モデル一式と生成物はこれとは別に数十GBから100 GB以上使用することがあります。

## 4. ComfyUIの準備

### 4.1 既にComfyUIを利用している場合

再インストールは不要です。LocalCreatorは既存ComfyUIを変更せず、HTTP APIを通してモデルとノードを確認し、通常の生成ジョブを送信します。

1. 既存ComfyUIを通常どおり起動します。
2. ブラウザーで `http://127.0.0.1:8188` が開くことを確認します。
3. LocalCreatorの「設定」を開きます。
4. ComfyUIルートフォルダーとサーバーURLを指定します。
5. 「保存」を押し、「接続テスト」を実行します。

標準的なルート例:

```text
D:\AI\Data\Packages\ComfyUI
```

標準的なサーバーURL:

```text
http://127.0.0.1:8188
```

### 4.2 初めてComfyUIを導入する場合

NVIDIA GPUを使用する一般利用者にはComfyUI Desktopが分かりやすい選択です。公式Windows版のインストール先には空のSSDフォルダーを指定し、GPU選択ではNVIDIAを選択します。ComfyUI Desktopは現在ベータ扱いのため、更新前にはワークフローと設定をバックアップしてください。

ComfyUI Portableを使う場合は、公式配布物をローカルSSDへ展開し、NVIDIA用の起動バッチから開始します。企業PCでは、展開先とWindows Defenderの規則を管理者へ確認してください。

LocalCreatorはComfyUI、モデル、カスタムノードを自動インストールしません。既存環境を勝手に更新、削除、停止することもありません。

### 4.3 Stability Matrixを利用する場合

Stability Matrixが管理するComfyUIパッケージを起動してからLocalCreatorを接続します。静止画モデルの共有フォルダー例は次のとおりです。

```text
D:\AI\Data\Models\DiffusionModels
```

ComfyUI単体の一般的な保存先は次のとおりです。

```text
D:\AI\Data\Packages\ComfyUI\models\diffusion_models
```

LocalCreatorのモデル一覧は、ファイルシステムを直接走査した結果ではなく、接続先ComfyUIがAPIで公開した一覧を基準にします。共有モデルが表示されない場合は、Stability MatrixまたはComfyUIの追加モデルパス設定を修正し、ComfyUIを再起動してください。

## 5. モデルとカスタムノード

生成画面で「モデル読込」を押すと、LocalCreatorが読み取り専用でComfyUIのモデルとノードを検査します。不足項目が表示された場合はComfyUI側へ導入し、ComfyUIを再起動してから再検査してください。

| 機能 | 現在検証している主なモデル例                                                              | 補助モデル／条件                                                                         |
| ---- | ----------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| 画像 | `zImageBase_base.safetensors`、`z_image_turbo_bf16.safetensors`                           | `qwen_3_4b.safetensors`、`ae.safetensors`、`RealESRGAN_x4plus.safetensors`相当のx4モデル |
| 動画 | LTX-2.3互換checkpoint。`10Eros_v1_bf16.safetensors`、`sulphur_dev_bf16.safetensors`も候補 | LTX/Gemma text encoder、distilled LoRA、spatial latent x2 upscaler、公式2段階ノード群    |
| 音楽 | `ace_step_1.5_turbo_aio.safetensors`                                                      | ACE-Step 1.5 encode、latent、audio decode、`SaveAudioMP3`ノード群                        |
| 3D   | `hunyuan_3d_v2.1.safetensors`                                                             | Hunyuan3D 2.1 image conditioning、voxel-to-mesh、`SaveGLB`ノード群                       |

正確な必須ノード名は `08_COMFYUI_INTEGRATION.md` と各モデル文書を参照してください。互換性はファイル名だけでは判断できません。特に動画ではcheckpoint、LoRA、text encoder、latent upscalerを同じLTX-2.3プロファイルにそろえてください。

カスタムノードはPythonコードとして実行されます。配布元、ライセンス、コミット、更新履歴を確認できる信頼済みノードだけを導入してください。

## 6. LocalCreator Studioのインストール

### 6.1 一般利用者向け

内部評価では、次のNSISセットアップEXEを推奨します。

```text
LocalCreator Studio_0.1.0_x64-setup.exe
```

1. 配布元が提示したSHA-256を照合します。
2. セットアップEXEを起動します。
3. インストール後、スタートメニューからLocalCreator Studioを起動します。
4. 初回起動後に「設定」でComfyUI接続を登録します。

MSIは組織配布や管理ツール向けです。単体の `localcreator-studio-desktop.exe` も生成できますが、アンインストーラーや将来の更新導線を含まないため、通常配布にはセットアップEXEを使用してください。

現在の開発プレビュー成果物は未署名です。Windows SmartScreenが警告する可能性があります。不特定多数への公開配布前にAuthenticode署名とタイムスタンプを追加します。

### 6.2 開発者向けビルド

必要なもの:

- Node.jsとnpm
- Rust stable toolchain
- Microsoft C++ Build Tools
- Tauri 2が要求するWindowsビルド機能
- MSIも生成する場合はWiX実行に必要なWindows Script Host機能

リポジトリ直下で実行します。

```powershell
npm ci
npm run typecheck
npm run lint
npm test
npm run build
```

`npm run build` はTauri実行体、NSISセットアップEXE、WiX MSIを生成します。React/Viteの画面だけをビルドする場合は `npm run build:ui` を使用します。

成果物:

```text
target\release\localcreator-studio-desktop.exe
target\release\bundle\nsis\LocalCreator Studio_0.1.0_x64-setup.exe
target\release\bundle\msi\LocalCreator Studio_0.1.0_x64_en-US.msi
```

2026-07-22にWindows 11 x64で上記3成果物の生成を確認しました。これはビルド成功の確認であり、クリーンPCへのインストール、アップグレード、アンインストール、署名、全GPU構成の検証完了を意味しません。

## 7. 初回設定

1. ComfyUIを起動し、ブラウザーで接続できるまで待ちます。
2. LocalCreator Studioを起動します。
3. 右上の言語切替で日本語を選びます。初期値は日本語です。
4. 「設定」でComfyUIルートフォルダーを入力します。
5. サーバーURLへ通常は `http://127.0.0.1:8188` を入力します。
6. input/outputフォルダーを確認します。
7. 静止画モデルの場所として、Stability Matrix共有先またはComfyUIの `models\diffusion_models` を指定します。
8. 「保存」を押し、「接続テスト」が成功することを確認します。
9. 「プロジェクト」で保存先となるプロジェクトを作成します。
10. 使用する生成メニューで「モデル読込」を押し、準備完了を確認します。

通常の音楽生成はExisting ComfyUIを使用します。「単体ACE-Step API設定」は別のACE-Step APIを運用する場合だけに使う任意の上級者向け設定で、通常は未設定のままで構いません。

## 8. 日常の生成手順

### 8.1 共通手順

1. ComfyUIを起動します。
2. LocalCreatorを起動します。
3. 対象プロジェクトを選びます。
4. 生成メニューでモデルを読み込みます。
5. 必須入力と設定を確認します。
6. 生成ボタンを押します。
7. キューまたは生成画面で状態を確認します。
8. 完了後、結果をプレビューします。
9. 良い結果は「ダウンロード」でDownloadsへコピーします。
10. 不要な結果はギャラリーから削除します。

MVPではGPU負荷の高いLocalCreatorジョブを1件ずつ実行します。ComfyUI画面から同時に生成すると、ComfyUI側のキュー待ちやVRAM不足が発生することがあります。

### 8.2 画像

- Z-Image Base、Turbo、text encoder、VAE、x4 upscalerを選択します。
- プロンプト、ネガティブプロンプト、解像度、seedなどを設定します。
- `seed: -1` は毎回ランダムです。
- 「生成」はBase生成とアップスケール、Turbo仕上げを一度に実行します。
- 最終画像だけがLocalCreatorプロジェクトの `outputs\images` に恒久保存されます。

### 8.3 動画

- T2Vはテキストだけ、I2Vは静止画、IA2Vは静止画と音声を入力します。
- I2V/IA2Vはドラッグ＆ドロップまたはファイル選択を利用できます。
- IA2Vでは入力音声プレーヤーで内容と長さを確認します。
- 秒数は1から35秒です。20秒、24 FPSはLTX互換の481フレームへ正規化されます。
- 長尺と高解像度はVRAMと処理時間を大きく消費します。最初は5秒程度で確認してください。

### 8.4 音楽

- ACE-Step checkpoint、曲調、歌詞、言語、秒数、seedを設定します。
- インストゥルメンタルでは歌詞を使用しません。
- 現在の検証済み出力はMP3です。WAVは未対応です。
- 通常はComfyUIを使うため、単体ACE-Step APIの起動は不要です。

### 8.5 3D

- 背景が単純で、対象物全体が見える画像を使います。
- 現在は1枚画像から形状を生成するHunyuan3D 2.1プロファイルです。
- GLBは生成画面とギャラリーで回転、ズームできます。
- PBRテクスチャ、複数視点入力、自動背景除去は未対応です。

## 9. 保存場所とバックアップ

### 9.1 プロジェクト管理

- 「開く」は対象プロジェクトを画像、動画、音楽、3Dの保存先として選択します。
- 「名前変更」は表示名だけを変更し、プロジェクトIDと保存フォルダーは変えません。
- 「複製」は画像・動画などを含む独立したコピーを新しいIDで作成します。
- 「素材を追加」は選択した画像、音声、動画、3Dファイルをプロジェクトへコピーします。元ファイルは変更せず、同名ファイルも上書きしません。
- 「アーカイブ」は一覧と生成先から隠しますが、ファイルを削除しません。「アーカイブ済みも表示」から復元できます。
- 「書き出し」は選択先へ `.localcreator-project` で終わるフォルダーを作り、各ファイルのSHA-256検証情報を保存します。
- 「プロジェクトを読み込む」は上記フォルダーを検証してから、新しいIDのプロジェクトとして取り込みます。書き出し元は変更しません。

リンク、ジャンクション、改ざんまたは欠損した書き出しフォルダーは安全のため読み込めません。プロジェクト全体の完全削除とごみ箱はまだ提供していません。

### 9.2 保存場所

Windowsでの既定データルート:

```text
%APPDATA%\studio.localcreator.desktop
```

主な内容:

```text
settings.json
projects\
metadata\catalog.sqlite3
source-staging\
engine-logs\
```

プロジェクト生成物は次の配下です。

```text
projects\<project-folder>\outputs\images
projects\<project-folder>\outputs\videos
projects\<project-folder>\outputs\music
projects\<project-folder>\outputs\models3d
```

### 9.3 バックアップ手順

1. 実行中の生成がないことを確認します。
2. LocalCreatorを終了します。
3. `%APPDATA%\studio.localcreator.desktop` 全体を別ドライブへコピーします。
4. ComfyUIのワークフロー、追加モデルパス、カスタムノード一覧も別途保存します。
5. 重要な生成物はギャラリーからDownloadsまたは任意の管理フォルダーへコピーします。

プロジェクトフォルダー内のファイルをアプリ外から移動または削除すると、SQLiteカタログと実ファイルが不一致になります。操作は原則としてギャラリーのダウンロード／削除から行ってください。

## 10. 終了と更新

- 生成中はLocalCreatorとComfyUIを終了しないでください。
- キューが完了または失敗状態になったことを確認してから終了します。
- LocalCreatorを閉じても、外部から起動したComfyUIは停止しません。
- ComfyUIやカスタムノードの更新前に、現在のコミット、ノード一覧、ワークフロー、設定をバックアップします。
- 更新後は接続テストと各メニューのモデル読込を行い、短いスモーク生成から確認します。
- LocalCreatorのインストーラー更新では、既存ComfyUIを更新または変更しません。
- 前回終了時に処理中だったLocalCreatorジョブは次回起動時に「中断」として記録されます。生成済みファイルは削除されず、ComfyUIのジョブを自動停止または再実行しません。再生成前にComfyUIとギャラリーを確認してください。

## 11. トラブルシューティング

| 症状                         | 主な確認と対処                                                                                                                                                            |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ComfyUI is not reachable`   | ComfyUIを起動し、ブラウザーで `127.0.0.1:8188` を確認します。URL、ポート、ファイアウォール、二重起動を確認します。                                                        |
| モデルが一覧にない           | ComfyUI自身のモデル一覧で見えるか確認します。追加モデルパス、保存フォルダー、拡張子を確認し、ComfyUIを再起動します。                                                      |
| 生成ボタンが灰色             | プロジェクト、モデル読込、必須モデル、プロンプト、I2V/IA2V入力ファイルなどの不足表示を確認します。                                                                        |
| バックエンド状態で止まる     | ComfyUI画面のキューとコンソール、LocalCreatorのキュー、prompt IDを確認します。現在は全機能のWebSocketノード進捗が未実装のため、長い処理では表示更新が粗い場合があります。 |
| Out of Memory                | 他のGPUアプリを終了し、動画秒数、解像度、バッチ数を下げます。ComfyUIを再起動し、checkpointと補助モデルの組合せも確認します。                                              |
| 動画が乱れる／溶ける         | LTX-2.3互換checkpoint、distilled LoRA、text encoder、latent upscalerを同じプロファイルで使用します。短い秒数から段階的に増やします。                                      |
| 音楽が雑音になる             | ACE-Step 1.5用checkpointと必須ノードを確認します。一般画像checkpointを選んでいないか、ComfyUI上の成功ワークフローとモデルを照合します。                                   |
| 3Dプレビューが空             | GLBをダウンロードして別ビューアーで開きます。NVIDIAドライバー、WebView2、WebGLを確認します。GLB生成自体が成功しているかファイルサイズも確認します。                       |
| ギャラリーで「ファイルなし」 | プロジェクト内の実ファイルが外部操作で移動／削除されていないか確認します。不要な古いカタログ項目はギャラリーの削除で整理します。                                          |
| SmartScreen警告              | 現在の開発プレビューは未署名です。信頼できる配布元とSHA-256を確認します。公開版では署名済み成果物だけを使用してください。                                                 |

障害報告には次を添えてください。APIキー、個人情報、非公開プロンプト、入力メディアは同意なく添付しないでください。

- LocalCreatorのバージョン
- Windowsのバージョン
- GPU名、VRAM、NVIDIAドライバー
- RAMと空きディスク容量
- ComfyUIの導入方式とコミット／バージョン
- 選択したモデル、LoRA、encoder、VAE、upscaler
- 不足ノード表示
- LocalCreator job IDとComfyUI prompt ID
- エラー全文とComfyUIコンソールの関連部分

## 12. セキュリティとプライバシー

- ComfyUIは原則 `127.0.0.1` に限定し、認証なしでLANやインターネットへ公開しないでください。
- LocalCreatorのプロジェクト、プロンプト、歌詞、入力ファイルパスはローカル設定やプロジェクトに残る場合があります。
- 生成設定ファイルをサポートへ送る前に内容を確認してください。
- APIキーを通常のJSON、SQLite、ログ、スクリーンショットへ保存しないでください。
- 未知のカスタムノードやモデルには、任意コード、悪意あるpickle、ライセンス違反のリスクがあります。
- LocalCreatorのアンインストール前にデータをバックアップしてください。現在はアプリ内の全データ消去機能を提供していません。

## 13. 公開配布前に残っている作業

現在の生成機能を社内・限定評価用の実行体として配布することは可能です。ただし、一般公開MVPとしては少なくとも次が残っています。

1. OpenRouter、Groq Prompt Enhancer、Strongholdによる秘密情報保管、障害時フォールバック
2. FLUX.2／Qwen対応ワークフローとモデル互換性検証
3. 動画、音楽、3Dを含むキャンセルと再試行、全アダプターの正確な進捗表示
4. GPU、VRAM、RAM、ディスク、モデル／ノード互換性の診断とGPU別品質マトリクス
5. Managed ComfyUIの導入、修復、更新、ロールバック、ライセンス同意画面
6. クリーンなWindows環境でのE2E、インストール、アップグレード、アンインストール試験
7. Authenticode署名、タイムスタンプ、SBOM、第三者ライセンス確認、チェックサム、リリースノート

独立した画像アップスケール、ACE-Step WAV、Hunyuan3DのPBR／複数視点、モデル管理、プラグインマーケットプレイスは、現在の主要生成フローに必須ではない追加機能です。MVPへ含めるかはロードマップ決定が必要です。

## 14. Windows配布チェックリスト

公開する各バージョンで次を実施します。

- バージョン番号と変更履歴を確定
- `npm ci` から再現ビルド
- typecheck、lint、unit、Rust、E2Eテスト
- クリーンなWindows 11 x64環境でNSIS／MSIをインストール
- ComfyUI未起動時と起動済み時をテスト
- 画像、T2V、I2V、IA2V、音楽、3Dのスモーク生成
- NVIDIA GPU／VRAM別の互換性記録
- アップグレードとロールバック試験
- モデル、ワークフロー、カスタムノード、ライブラリのライセンス確認
- EXEとMSIへAuthenticode署名とタイムスタンプを付与
- SHA-256、SBOM、互換性表、既知の問題を公開
- 旧版とプロジェクトデータのバックアップ／復元を確認

## 15. 公式資料

- ComfyUI Windows Desktop: <https://docs.comfy.org/installation/desktop/windows>
- ComfyUI Portable: <https://docs.comfy.org/installation/comfyui_portable_windows>
- ComfyUIシステム要件: <https://docs.comfy.org/installation/system_requirements>
- ComfyUIトラブルシューティング: <https://docs.comfy.org/troubleshooting/overview>
- ComfyUI更新: <https://docs.comfy.org/installation/update_comfyui>
- Tauri Windowsインストーラー: <https://v2.tauri.app/distribute/windows-installer/>

関連するLocalCreator設計文書:

- `08_COMFYUI_INTEGRATION.md`
- `18_MODEL_ENGINE_INSTALLATION.md`
- `19_GPU_JOB_RESOURCE_MANAGEMENT.md`
- `24_PACKAGING_UPDATE_ROLLBACK.md`
- `25_LICENSE_COMPLIANCE.md`
- `29_CI_CD_RELEASE.md`
- `39_DEVELOPMENT_ROADMAP_PROGRESS.md`
