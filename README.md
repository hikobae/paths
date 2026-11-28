# paths

PATH 環境変数のエントリを 1 行ずつ表示する、シンプルなコマンドラインツールである。

## 対応環境

Windows (x86_64) 向けである。Linux と macOS でも動作するはずだが CI の対象外であり、動作を保証しない。

## 背景

Windows では PATH 環境変数がセミコロン (`;`) 区切りで 1 行に表示されるため、読みにくい。

```
C:\Windows\System32;C:\Program Files\bin;...
```

`paths` コマンドは、これを 1 行ずつ表示する。

```
C:\Windows\System32
C:\Program Files\bin
...
```

## 使い方

引数なしで実行する。

```powershell
paths
```

### 仕様

- 空のエントリ (`;;` や先頭・末尾の `;`) は表示しない。
- エントリの前後の空白は取り除かず、そのまま表示する。
- 重複したエントリも、そのまま表示する。
- 引用符で囲まれたエントリ (`"C:\a;b"`) は、`;` を含んでいても 1 つのエントリとして扱う。
- 不正な Unicode 列 (対になっていないサロゲートなど) は `U+FFFD` に置き換えて表示する。
- 出力先が先に閉じられた場合 (例: `paths | Select-Object -First 1`) は、エラーにせず正常終了する。

### 終了コード

| コード | 意味 |
| ------ | ---- |
| 0 | 正常終了 |
| 1 | PATH 環境変数が設定されていない、または標準出力への書き込みに失敗した |

## インストール

[Releases](https://github.com/hikobae/paths/releases) から `paths-<タグ>-windows-x86_64.zip` をダウンロードして展開し、`paths.exe` を PATH の通ったフォルダーに置く。

同じ場所の `.sha256` ファイルで、ダウンロードしたファイルを検証できる。次のコマンドで表示されたハッシュ値が、`.sha256` ファイルの内容と一致することを確認する。

```powershell
(Get-FileHash .\paths-<タグ>-windows-x86_64.zip -Algorithm SHA256).Hash.ToLower()
```

## ソースからのビルド

Rust 1.85 以上が必要である。

```powershell
cargo build --release
```

実行ファイルは `target\release\paths.exe` に生成される。

`cargo install --path .` で `%USERPROFILE%\.cargo\bin` にインストールすることもできる。

## テスト

```powershell
cargo test --locked
```

## License

This project is licensed under the MIT License.

Third-party dependency licenses are listed in
[LICENSE-THIRD-PARTY.md](LICENSE-THIRD-PARTY.md).

## Author

TAKAHASHI Satoshi <hikobae@gmail.com>
