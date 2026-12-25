
# ブログ

[dotfiles](https://github.com/thukumo/dotfiles)にて、自宅サーバ`mouse-3`にデプロイ\
[https://blog.tsukumo.f5.si/](https://blog.tsukumo.f5.si/)にて公開


## スタック

Rust

- Leptos 0.8 (SSR + Hydrate)
- Axum
- Comrak (Markdownパーサ, レンダラ)

Nix

- crane (依存関係のキャッシュ付き Rustビルド)
- nixpkgs.dockertools (OCIイメージの作成)

## 記事フォーマット

先頭に

```
{
  "title": "<タイトル>",
  "description": "<概要>",
  "tags": ["<記事のタグ>"]
}

###END
```

でメタデータを指定。`###END`以降をMarkdownとしてレンダリング。

