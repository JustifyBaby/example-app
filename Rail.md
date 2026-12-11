# **Ruby on Rails の使い方**

Ruby on Rails（Rails）は、Ruby製のフルスタックWebアプリケーションフレームワークです。

Next.jsやLaravelを触ったことがあるなら、**Laravelにかなり近いフレームワーク**だと考えると分かりやすいです。ルーティング、ORM、マイグレーション、バリデーション、HTML生成などが標準で用意されています。

## **1. Next.js・Laravelとの対応関係**

| 機能             | Rails         | Next.jsでの構成例 | Laravel    |
| ---------------- | ------------- | ----------------- | ---------- |
| ルーティング     | routes.rb     | App Router        | web.php    |
| ORM              | Active Record | Prisma / Drizzle  | Eloquent   |
| Controller       | Controller    | Route Handler     | Controller |
| HTML生成         | ERB           | JSX / TSX         | Blade      |
| マイグレーション | 標準搭載      | Prisma / Drizzle  | 標準搭載   |
| バリデーション   | Active Record | Zod               | Validator  |
| CLI              | rails         | next              | artisan    |
| 対話型コンソール | rails console | Node REPL         | tinker     |

## **2. インストール（WSL2・Ubuntu）**

Windows環境ならWSL2上で動かすのがおすすめです。

まず、Ruby 3.3以降など、Rails 8.1に対応したRubyを導入します。Rubyのバージョン管理には `mise` が便利です。

```
curl https://mise.run | sh
echo 'eval "$(~/.local/bin/mise activate bash)"' >> ~/.bashrc
source ~/.bashrc

mise use --global ruby@3.4
```

Railsをインストールします。

```
gem install rails
```

確認：

```
ruby -v
rails -v
```

Rubyにおける `gem` は、Node.jsにおける `npm` に相当します。

## **3. プロジェクトの作成**

### **通常のフルスタック構成**

```
rails new myapp
cd myapp
bin/rails server
```

[http://localhost:3000](http://localhost:3000?utm_source=chatgpt.com) でアクセスできます。

### **PostgreSQLを使う場合**

```
rails new myapp -d postgresql
```

### **Tailwind CSSを使う場合**

```
rails new myapp --css tailwind
```

### **Next.jsと組み合わせるAPI専用構成**

```
rails new myapi --api -d postgresql
```

### **オプション一覧**

```
rails new --help
```

`rails new` は、Next.jsの `create-next-app` に相当します。

[image](https://www.google.com/s2/favicons?domain=https://guides.rubyonrails.org&sz=32)

Ruby on Rails Guides+1

## **4. ディレクトリ構造**

```
myapp/
├── app/
│   ├── controllers/
│   ├── models/
│   ├── views/
│   ├── helpers/
│   ├── jobs/
│   ├── mailers/
│   └── assets/
├── config/
│   ├── routes.rb
│   └── database.yml
├── db/
│   ├── migrate/
│   ├── schema.rb
│   └── seeds.rb
├── public/
├── test/
├── Gemfile
└── Gemfile.lock
```

| ファイル・ディレクトリ | 役割                           |
| ---------------------- | ------------------------------ |
| `controllers/`         | リクエスト処理                 |
| `models/`              | データベース・ビジネスロジック |
| `views/`               | HTMLの生成                     |
| `jobs/`                | バックグラウンド処理           |
| `mailers/`             | メール送信                     |
| `routes.rb`            | ルーティング定義               |
| `database.yml`         | DB接続設定                     |
| `schema.rb`            | 現在のDBスキーマ               |
| `Gemfile`              | package.jsonに相当             |
| `Gemfile.lock`         | package-lock.jsonに相当        |

## **5. CRUDを一撃で作る（Scaffold）**

Railsの特徴的な機能です。

```
bin/rails generate scaffold Post title:string body:text published:boolean
```

短縮形もあります。

```
bin/rails g scaffold Post title:string body:text published:boolean
```

その後、マイグレーションします。

```
bin/rails db:migrate
bin/rails server
```

[http://localhost:3000/posts](http://localhost:3000/posts?utm_source=chatgpt.com) にアクセスすると、投稿管理画面が利用できます。

## **Posts**

＋ New post

**Hello Rails**

Published: true

Show this post

**My first application**

Published: true

Show this post

**Learning Active Record**

Published: false

Show this post

Scaffoldで生成されるCRUD画面のイメージ（実際の画面とは異なります）

これだけで以下が生成されます。

- 一覧・詳細画面
- 新規作成・編集画面
- 削除処理
- Controller
- Model
- マイグレーション
- ルーティング
- テストコード

Next.jsで個別に実装していたものをまとめて生成するイメージです。

## **6. MVCの仕組み**

### **Router**

`config/routes.rb`

```
Rails.application.routes.draw do
  root "posts#index"

  resources :posts
end
```

`resources :posts` だけで、RESTfulなルーティングが生成されます。

| HTTP Method | URL             | Controllerのメソッド |
| ----------- | --------------- | -------------------- |
| GET         | /posts          | index                |
| GET         | /posts/:id      | show                 |
| GET         | /posts/new      | new                  |
| POST        | /posts          | create               |
| GET         | /posts/:id/edit | edit                 |
| PATCH / PUT | /posts/:id      | update               |
| DELETE      | /posts/:id      | destroy              |

### **Model**

`app/models/post.rb`

```
class Post < ApplicationRecord
  validates :title, presence: true
  validates :body, length: { minimum: 10 }
end
```

Active Recordを継承することで、DB操作が利用できるようになります。

### **Controller**

`app/controllers/posts_controller.rb`

```
class PostsController < ApplicationController
  def index
    @posts = Post.all
  end

  def show
    @post = Post.find(params[:id])
  end
end
```

`@posts` はインスタンス変数で、Viewからも参照できます。

### **View**

`app/views/posts/index.html.erb`

```
<h1>Posts</h1>

<% @posts.each do |post| %>
  <div>
    <h2><%= post.title %></h2>
    <p><%= post.body %></p>
  </div>
<% end %>
```

ERBの記法は次のとおりです。

| 記法         | 用途             |
| ------------ | ---------------- |
| `<% ... %>`  | Rubyコードの実行 |
| `<%= ... %>` | 実行結果の出力   |
| `<%# ... %>` | コメント         |

## **7. Active Record（ORM）**

PrismaやDrizzleを知っているなら、ここは比較的簡単だと思います。

| 操作     | Rails                         | Prisma                                 |
| -------- | ----------------------------- | -------------------------------------- |
| 全件取得 | `Post.all`                    | `prisma.post.findMany()`               |
| ID検索   | `Post.find(1)`                | `prisma.post.findUniqueOrThrow(...)`   |
| 条件検索 | `Post.where(published: true)` | `prisma.post.findMany({ where: ... })` |
| 作成     | `Post.create!(...)`           | `prisma.post.create(...)`              |
| 更新     | `post.update!(...)`           | `prisma.post.update(...)`              |
| 削除     | `post.destroy!`               | `prisma.post.delete(...)`              |
| 件数取得 | `Post.count`                  | `prisma.post.count()`                  |

実際には次のように書きます。

```
# SELECT
posts = Post.where(published: true)
            .order(created_at: :desc)
            .limit(10)

# INSERT
post = Post.create!(
  title: "Hello",
  body: "Hello Ruby on Rails",
  published: true
)

# UPDATE
post.update!(title: "Updated title")

# DELETE
post.destroy!
```

Railsでは、ORMの操作がモデルクラスに直接結びついています。

## **8. マイグレーション**

### **テーブル作成**

```
bin/rails g model User name:string email:string
```

生成されたマイグレーションファイル：

```
class CreateUsers < ActiveRecord::Migration[8.1]
  def change
    create_table :users do |t|
      t.string :name
      t.string :email

      t.timestamps
    end
  end
end
```

### **カラムの追加**

```
bin/rails g migration AddAgeToUsers age:integer
```

### **DBへの反映**

```
bin/rails db:migrate
```

### **ロールバック**

```
bin/rails db:rollback
```

Prismaと異なり、基本的にマイグレーションファイルを作成して、その結果が `schema.rb` に反映される仕組みです。

## **9. REST APIとして利用する**

Next.js + Railsという構成も可能です。

**Next.js / React**

Frontend・UI

↕ HTTP / JSON

**Ruby on Rails**

Controller・認証・ビジネスロジック

↕ Active Record

**PostgreSQL**

Database

Controllerはこのようになります。

```
class PostsController < ApplicationController
  def index
    render json: Post.all
  end

  def show
    render json: Post.find(params[:id])
  end

  def create
    post = Post.create!(post_params)
    render json: post, status: :created
  end

  private

  def post_params
    params.require(:post).permit(:title, :body)
  end
end
```

`permit` は更新・作成を許可するフィールドを制限する仕組みです。型や値のバリデーションについてはModel側で行います。

別オリジンのNext.jsからアクセスする場合は、別途CORSの設定が必要になります。

## **10. Rails 8の標準機能**

Railsは外部ライブラリを大量に導入しなくても開発できるのが強みです。

| 機能                     | Railsの仕組み              |
| ------------------------ | -------------------------- |
| ORM                      | Active Record              |
| 認証                     | Authentication Generator   |
| キャッシュ               | Solid Cache                |
| バックグラウンドジョブ   | Solid Queue                |
| WebSocket                | Action Cable / Solid Cable |
| メール送信               | Action Mailer              |
| ファイルアップロード     | Active Storage             |
| フロントエンドの動的更新 | Hotwire / Turbo / Stimulus |
| デプロイ                 | Kamal                      |
| テスト                   | Minitest                   |

認証の基本実装も生成できます。

```
bin/rails generate authentication
bin/rails db:migrate
```

ただし、ユーザーの新規登録画面などは別途実装が必要です。

## **11. よく使うコマンド一覧**

| コマンド                 | 用途                                   |
| ------------------------ | -------------------------------------- |
| `rails new app`          | プロジェクト作成                       |
| `bin/rails s`            | サーバー起動                           |
| `bin/rails c`            | 対話型コンソール                       |
| `bin/rails g model`      | Model生成                              |
| `bin/rails g controller` | Controller生成                         |
| `bin/rails g scaffold`   | CRUD一式生成                           |
| `bin/rails g migration`  | マイグレーション生成                   |
| `bin/rails db:create`    | DB作成                                 |
| `bin/rails db:migrate`   | DB更新                                 |
| `bin/rails db:seed`      | 初期データ投入                         |
| `bin/rails routes`       | ルーティング一覧                       |
| `bin/rails test`         | テスト実行                             |
| `bundle install`         | 依存関係のインストール                 |
| `bundle add xxx`         | ライブラリ追加                         |
| `bin/dev`                | 開発用プロセスの起動（対応構成の場合） |

## **12. Next.js経験者なら何から学ぶべきか**

おすすめの学習順序は以下です。

1. **Rubyの基本文法**

   クラス、ブロック、シンボル、ハッシュ

2. **Scaffold**

   CRUDを生成して各ファイルの役割を把握する

3. **Active Record**

   DB操作、リレーション、バリデーション

4. **Controller・Routing**

   REST APIを実装する

5. **Hotwire**

   Reactを使わない動的なフロントエンド開発

6. **認証・キャッシュ・ジョブ**

   Railsの標準機能を活用する

特にRailsの面白いところは **Convention over Configuration（設定より規約）** という設計思想です。

例えば、`Post` クラスを定義すると、規約に従って `posts` テーブルと対応します。ファイル名やクラス名などから対応関係を推論するため、設定コードをかなり削減できます。

Next.jsでPrisma、Zod、認証ライブラリ、メール送信ライブラリなどを組み合わせて構築していたものを、一つの統合されたフレームワークで扱えるのがRailsの魅力です。

参考資料：

- [日本語Railsガイド](https://railsguides.jp/?utm_source=chatgpt.com)
- [公式Railsガイド（英語）](https://guides.rubyonrails.org/?utm_source=chatgpt.com)
- [Rails APIリファレンス](https://api.rubyonrails.org/?utm_source=chatgpt.com)

今回はRails 8.1系を想定し、通常のMVC構成とAPI専用構成の両方を紹介しました。コードの実行検証までは行っていません。
