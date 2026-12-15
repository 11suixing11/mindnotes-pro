<div align="center">
  <img src=".github/cover.svg" width="100%" alt="MindNotes Pro ローカルファーストのホワイトボード" />
  <p><strong>スライドに書き込み、白紙に図を描き、アイデアをマインドマップに整理。</strong><br />アカウントは不要です。データは手元の端末に保存されます。</p>
  <p>
    <a href="https://11suixing11.github.io/mindnotes-pro/"><img src="https://img.shields.io/badge/Web_アプリを開く-0f7d78?style=for-the-badge" alt="Web アプリを開く" /></a>
    <a href="https://github.com/11suixing11/mindnotes-pro/releases/download/v5.3.0/mindnotes-pro-v5.3.0-windows-x64-setup.exe"><img src="https://img.shields.io/badge/Windows_x64-514bb8?style=for-the-badge" alt="Windows x64 インストーラー" /></a>
    <a href="https://github.com/11suixing11/mindnotes-pro/releases/tag/v5.3.0"><img src="https://img.shields.io/badge/ダウンロード-v5.3.0-1b4356?style=for-the-badge" alt="v5.3.0 のダウンロード一覧" /></a>
  </p>
  <p><a href="README.md">English</a> · <a href="README_CN.md">简体中文</a> · <strong>日本語</strong> &nbsp; | &nbsp; <a href="CHANGELOG.md">変更履歴</a> · <a href="https://github.com/11suixing11/mindnotes-pro/issues">フィードバック</a></p>
</div>

## 使い方を選ぶ

| 環境         | 入手方法                                                                                                                                                                                                                                                                 | できること                                                                                     |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------- |
| ブラウザー   | [キャンバスを開く](https://11suixing11.github.io/mindnotes-pro/)                                                                                                                                                                                                         | 描画やマインドマップの編集。初回読み込み後はオフラインでも使えます。                           |
| Windows x64  | [インストーラー](https://github.com/11suixing11/mindnotes-pro/releases/download/v5.3.0/mindnotes-pro-v5.3.0-windows-x64-setup.exe) · [ポータブル版](https://github.com/11suixing11/mindnotes-pro/releases/download/v5.3.0/mindnotes-pro-v5.3.0-windows-x64-portable.exe) | 常駐ツールバーから画面注釈と独立した最前面のボードを呼び出せます。                             |
| Linux x64    | [AppImage](https://github.com/11suixing11/mindnotes-pro/releases/download/v5.3.0/mindnotes-pro-v5.3.0.AppImage)                                                                                                                                                          | 実行権限を付けて起動します。最前面表示とマウス透過の動作はデスクトップ環境によって異なります。 |
| セルフホスト | [静的ファイル](https://github.com/11suixing11/mindnotes-pro/releases/download/v5.3.0/mindnotes-pro-v5.3.0.tar.gz)                                                                                                                                                        | 展開して HTTPS で配信します。アプリ用のバックエンドは不要です。                                |

画面の表示言語は簡体字中国語です。Windows 版は未署名です。[SHA256SUMS](https://github.com/11suixing11/mindnotes-pro/releases/download/v5.3.0/SHA256SUMS) でダウンロードしたファイルを確認できます。ポータブル版もデータを端末のユーザープロファイルに保存します。別の端末に移す場合は JSON を書き出してください。

## スライドに書き込んで、そのまま次のページへ

<p align="center"><img src=".github/floating-toolbar.png" width="700" alt="ディスプレイ選択用のチェックボックス、画面注釈、ボード、描画ツール、マインドマップをまとめた常駐ツールバー" /></p>

1. 常駐ボタンを開きます。起動時はメインディスプレイが選択されています。変更するには **会话屏幕** で 1 台以上にチェックを入れ、**应用** を押してから **屏幕批注** を選びます。
2. <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>D</kbd> で注釈を残したまま背後のスライドを操作できます。もう一度押すと描画に戻ります。
3. **白板** を選ぶとサイズ変更可能なボードが開きます。ボードの上部では用紙の種類と背景色だけを変更できます。描画、元に戻す操作、書き出しは常駐ツールバーから、レイヤー、テンプレート、ペン入力の設定は **更多** から開きます。
4. <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>W</kbd> で表示を切り替え、トレイメニューから終了します。

キャンバスを別の画面に移すには、元の画面のチェックを外して移動先にチェックを入れ、**应用** を押します。複数の画面を選ぶと、画面ごとに独立したキャンバスが開きます。キャンバスをクリックするとツールバーもその画面に移動します。再起動後は 2 台目を再び選択すると、描画を続けられます。

注釈とボードは描画内容、操作履歴、復旧用の下書きを別々に保存します。注釈を書き出すときに背後のスライドは含まれません。

## 星空観察の計画をマインドマップに

Web 版の **思维导图** または常駐ツールバーの **导图** を選びます。中央のトピックをダブルクリックして名前を変更し、トピックを選んで <kbd>Tab</kbd> で子トピック、<kbd>Enter</kbd> で兄弟トピックを追加します。枝の配置を整えるには、Web 版では **整理**、常駐ツールバーでは **更多 → 整理导图** を選びます。

<p align="center"><img src=".github/stargazing.png" width="900" alt="星空観察の時間、場所、持ち物を三つの枝にまとめたマインドマップ" /></p>

**テキストから図を作る。** 次の 3 行をコピーし、キャンバスで <kbd>Ctrl</kbd> + <kbd>V</kbd> を押してください。直接貼り付けられない場合は、Web 版の **文件** または常駐ツールバーの **导出当前画布** を開きます。**粘贴 Mermaid 代码** を選んで貼り付け、**生成到画布** を押してください。図形を動かしたり、ラベルを書き換えたりできます。

```text
flowchart LR
  A[天気を確認] --> B{晴れ？}
  B -->|はい| C[星を見に行く]
```

Mermaid のフローチャートとマインドマップの構文の一部に対応しています。内蔵マインドマップは右向きのツリーです。枝の折りたたみと `.xmind` ファイルには対応していません。

## スケッチから配布資料まで

| 目的           | ツール                                                                                            |
| -------------- | ------------------------------------------------------------------------------------------------- |
| 手書き         | 対応ペンの筆圧調整、ペンの後端やサイドボタンによる消去、図形、文字、画像。                        |
| 整理           | レイヤー、グループ化、整列、ロック、スナップ、グリッド、内蔵テンプレート 5 種と自作テンプレート。 |
| 教材に書き込む | 背景画像を取り込み、画面に合わせて拡大するかタイル状に配置します。                                |
| 共有           | 表示倍率にかかわらず、表示対象のコンテンツ全体を透過 PNG、JPEG、PDF、SVG で書き出せます。         |

> [!IMPORTANT]
> **更新やサイトデータの削除の前にバックアップしてください。** Web 版では **文件 → JSON 备份** を選びます。デスクトップ版では保存したいキャンバスを一つずつクリックし、常駐ツールバーの **导出当前画布 → JSON 备份** を選びます。ブラウザーはオリジンごとに 1 枚のボードを IndexedDB に保存します。デスクトップ版の保存先は別です。インポートすると検証後に現在のボードが置き換わります。クラウド同期、リアルタイム共同編集、描画内容の分析はありません。

<details>
<summary><strong>ソースからの起動と検証</strong></summary>

Node.js 22.22.2 以降と npm が必要です。

```bash
git clone https://github.com/11suixing11/mindnotes-pro.git
cd mindnotes-pro
npm ci --include=dev
npm run dev
```

[localhost:3000](http://localhost:3000) を開きます。`npm run dev:desktop` では Vite と Electron が同時に起動します。

| コマンド                                   | 内容                                                                           |
| ------------------------------------------ | ------------------------------------------------------------------------------ |
| `npm run check`                            | Lint、型、依存関係、単体テスト、Web ビルド                                     |
| `npx playwright install chromium`          | 初回 E2E テスト用のブラウザーをインストール                                    |
| `npm run test:e2e`                         | ビルドとブラウザーの主要操作の検証                                             |
| `npm run test:desktop`                     | Windows と PowerShell 7 でウィンドウの重なり、マウス透過、再起動後の復旧を検証 |
| `npm run build:desktop -- --publish never` | 実行環境向けのパッケージを `release/` に出力                                   |

デスクトップテストは `temp/desktop-qa/` に専用プロファイルを作成し、マウスを一時的に動かして元の位置に戻します。単体テストには `NODE_ENV=test` を使用してください。Node 26 では `NODE_OPTIONS=--no-experimental-webstorage` で jsdom との競合を回避できます。

</details>

<details>
<summary><strong>保存と移行</strong></summary>

現在のデータベースは `mindnotes-pro-v5` です。初回起動時に利用可能な v4 データを読み取り専用で取り込み、元のデータベースを保持します。空の状態では以前の `mindnotes-drawing-data` の移行も試みます。v5 JSON と互換性のある旧形式を読み込めます。ファイルが破損している場合はエラーが表示されます。

</details>

## プロジェクト

[コントリビューション](CONTRIBUTING.md) · [設計](ARCHITECTURE.md) · [ロードマップ](ROADMAP.md) · [セキュリティ](SECURITY.md) · [MIT ライセンス](LICENSE)
