<div align="center">
  <img src="public/icons/icon-192x192.png" width="88" alt="MindNotes Pro アイコン" />
  <h1>MindNotes Pro</h1>
  <p><strong>画面注釈、自由描画、マインドマップのためのデスクトップ常駐ホワイトボード。</strong></p>
  <p>アカウント、クラウドワークスペース、描画内容の分析はありません。開いてすぐに描けます。</p>
  <p>
    <a href="https://11suixing11.github.io/mindnotes-pro"><strong>Web アプリを開く</strong></a>
    ·
    <a href="README.md">English</a>
    ·
    <a href="README_CN.md">中文</a>
  </p>
  <p>
    <a href="https://github.com/11suixing11/mindnotes-pro/actions/workflows/ci.yml"><img src="https://github.com/11suixing11/mindnotes-pro/actions/workflows/ci.yml/badge.svg" alt="CI status" /></a>
    <img src="https://img.shields.io/badge/version-5.1.2-0f766e" alt="Version 5.1.2" />
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-2563eb" alt="MIT License" /></a>
    <img src="https://img.shields.io/badge/storage-local--first-16a34a" alt="Local-first storage" />
  </p>
</div>

<p align="center">
  <img src=".github/floating-toolbar.png" width="700" alt="画面注釈、ホワイトボード、描画、マインドマップのフローティングツールバー" />
</p>

<p align="center">
  <img src=".github/mindmap-board.png" width="900" alt="独立したデスクトップボード上の編集可能なマインドマップ" />
</p>

## デスクトップのフローティングワークスペース

Electron 版は最前面の小さなボタンから起動します。ボタンを展開すると、透明な画面注釈とサイズ変更可能な独立ボードを切り替えられます。ツールバーの見出しやボタン右下のグリップをドラッグして位置を変更できます。

- **画面注釈**: モードに入った時点でマウスポインターがあるディスプレイに描画します。マウス透過を有効にすると、注釈を残したまま背後のアプリを操作できます。
- **独立ボード**: 描画、テンプレート、レイヤー、エクスポートを備えた最前面のボードを開きます。
- **マインドマップ**: 中心トピックを作成し、選択後に `Tab` で子トピック、`Enter` で兄弟トピックを追加します。ダブルクリックで文字を編集し、**整理**でツリーを再配置します。
- **表示と終了**: `Ctrl+Alt+W` で表示・折りたたみ、`Ctrl+Alt+D` で注釈のマウス透過を切り替えます。トレイメニューからもボード、注釈、終了を選べます。

注釈と独立ボードは別々の永続 Electron セッションを使い、描画内容、操作履歴、復旧用の下書きを分離します。エクスポートに背後のデスクトップ画像は含まれません。

この未リリースの開発プレビューは、Excalidraw の自由なキャンバスとオブジェクト編集、XMind のトピックと分岐操作を参考にしています。現在は右向きツリー配置のみで、`.xmind` ファイル、折りたたみ、複数ディスプレイへの同時注釈、レーザーポインター、画面キャプチャには対応していません。

```bash
npm ci --include=dev
npm run dev:desktop
```

`npm run build:desktop` で現在のプラットフォーム向けにパッケージ化します。ブラウザーでも描画とマインドマップを利用できます。最前面表示とマウス透過は Electron の機能です。

## v5 でできること

MindNotes Pro は空のキャンバスから始まり、すぐに操作できます。v5 はデモ機能を増やすのではなく、基本的な作業を最後まで完了できることを重視しています。

| 領域           | 現在の動作                                                                           |
| -------------- | ------------------------------------------------------------------------------------ |
| 描画           | 複数のブラシ、筆圧ストローク、四角形、円、線、矢印、テキスト、画像                   |
| 編集           | 選択、移動、リサイズ、回転、グループ化、ロック、コピー、取り消し、やり直し、部分消去 |
| ワークスペース | 1 枚のボード、レイヤー、背景、グリッド、スナップ、ズーム                             |
| テンプレート   | 5 個の組み込みテンプレートと、キャンバスから作成するカスタムテンプレート             |
| 保存           | IndexedDB への自動保存。設定とカスタムテンプレートも端末内に保存                     |
| 入出力         | 全内容の PNG、JPEG、PDF、SVG。v5 JSON バックアップと v4、v3、旧形式のインポート      |
| 実行環境       | Web、オフライン PWA、Electron のフローティングツールバー・画面注釈・独立ボード       |

## ローカルファーストの範囲

- 現在のボードはブラウザーの IndexedDB `mindnotes-pro-v5` に保存されます。
- 初回起動時に利用可能な v4 データを読み取り専用でインポートし、元の `mindnotes-pro-v4` データベースは削除しません。
- アカウント、ホスト型同期、リアルタイム共同編集は提供しません。
- サイトデータを消去するとローカルボードも失われる場合があります。重要な作業は JSON でバックアップしてください。
- JSON のインポートは現在のボードを置き換え、2 枚目のボードを開くことはありません。

## クイックスタート

必要環境: Node.js `>=22.22.2` と npm。

```bash
git clone https://github.com/11suixing11/mindnotes-pro.git
cd mindnotes-pro
npm ci
npm run dev
```

開発サーバーは [http://localhost:3000](http://localhost:3000) で起動します。

## 主なコマンド

| コマンド                | 用途                                                |
| ----------------------- | --------------------------------------------------- |
| `npm run dev`           | Web 開発サーバーを起動                              |
| `npm run build`         | 型チェックと Web ビルド                             |
| `npm run test:run`      | Vitest を一度実行                                   |
| `npm run test:coverage` | カバレッジ基準付きテストを実行                      |
| `npm run test:e2e`      | ビルド後に Chromium の主要ユーザーフローを実行      |
| `npm run test:desktop`  | Windows のネイティブウィンドウ操作をビルド・検証    |
| `npm run lint`          | ESLint を実行                                       |
| `npm run check`         | lint、テスト、Web ビルド、Electron 型チェックを実行 |
| `npm run dev:desktop`   | Vite と Electron を同時に起動                       |
| `npm run build:desktop` | 現在のデスクトップ環境向けにパッケージ化            |

初回の E2E 実行前にブラウザーをインストールします。

```bash
npx playwright install chromium
```

Windows のネイティブテストは `temp/desktop-qa/` 内の独立したテストプロファイルを使います。マウス透過の検証時にポインターを一時的に移動し、終了後に元の位置へ戻します。レポートと画像も同じディレクトリに保存します。

Node 26 の単体テストでは、ネイティブ Web Storage と jsdom の競合を避けるために `NODE_OPTIONS=--no-experimental-webstorage` を設定できます。React テストは `NODE_ENV=test` で実行してください。

## データとエクスポート

画像とボードのエクスポートは、現在のパンやズームではなく、表示対象になっているボード全体の境界を使います。PNG は透明背景、JPEG と PDF はボード背景、SVG は可能な範囲でベクター要素を保持します。

v5 JSON は `format: "mindnotes-pro-backup"` と `version: 5` を持つ明示的な形式です。v4、v3、旧形式もインポートできます。壊れたファイルや未対応バージョンはエラーになり、現在のボードを暗黙に破棄しません。

## 構成

```text
src/
├── canvas/        描画、ジオメトリ、ブラシ、エクスポート
├── components/    React UI とブラウザー操作
├── eraser/        シンプルな幾何消去と空間インデックス
├── keyboard/      ショートカット定義
├── store/         Zustand、IndexedDB、スキーマ、バックアップ
└── templates/     組み込み・カスタムテンプレート

electron/
├── main.mts       ツールバー、画面注釈、独立ボード、トレイ、ショートカット
└── preload.cts    サンドボックス化したレンダラー用の制限付き IPC ブリッジ

e2e/               Playwright の主要ユーザーフロー
```

詳しい責務は [ARCHITECTURE.md](ARCHITECTURE.md)、今後の優先順位は [ROADMAP.md](ROADMAP.md) を参照してください。

## コントリビューション

範囲の明確なバグ修正、回帰テスト、アクセシビリティ改善、正確なドキュメント更新を歓迎します。Pull Request の前に [CONTRIBUTING.md](CONTRIBUTING.md) を確認してください。

セキュリティ報告は [SECURITY.md](SECURITY.md)、変更履歴は [CHANGELOG.md](CHANGELOG.md) を参照してください。

## ライセンス

[MIT](LICENSE)
