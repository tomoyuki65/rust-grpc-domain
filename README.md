# RustのtonicによるDDD構成のAPIサンプル
Rustのフレームワーク「tonic（gRPC）」およびDDD（ドメイン駆動設計）によるバックエンドAPI開発用サンプルです。  
  
<br />
  
## DDDのディレクトリ構成　　
ディレクトリ構成としてはDDDの思想に基づいたレイヤードアーキテクチャを採用しています。  
  
```
/proto（スキーマ定義）
/src
 ├── /application（アプリケーション層）
 |    └── usecase（ユースケース層）
 |
 ├── /config（コンフィグ設定）
 |
 ├── /domain（ドメイン層）
 |    ├── model（ドメインモデルの定義。ビジネスロジックは可能な限りドメインに集約させる。）
 |    ├── （仮）repository（リポジトリのインターフェース定義）
 |    └── （仮）service（外部サービスのインターフェース定義）
 |
 ├── /infrastructure（インフラストラクチャ層）
 |    ├── logger（ロガーの実装。インターフェース部分はユースケース層で定義。）
 |    ├── （仮）database（データベース設定）
 |    ├── （仮）persistence（リポジトリの実装。DB操作による永続化層。）
 |    ├── （仮）cache（キャッシュを含めたリポジトリの実装。インターフェースはリポジトリと同一。）
 |    └── （仮）externalapi（外部サービスの実装）
 |
 ├── /presentation（プレゼンテーション層）
 |    ├── interceptor（インターセプターの定義）
 |    ├── middleware（ミドルウェアの定義）
 |    ├── router（ルーター設定）
 |    └── server（サーバー層（ハンドラー層））
 |
 └── /registry（レジストリ。依存注入によるユースケースのインスタンスをAppStateにまとめる。）
```
> <span style="color:red">※（仮）のものは将来的に追加する想定の例</span>  
  
</br>
  
### APIの作成手順  
  1. ドメインの定義  
    ドメインを新規追加、または既存のドメインにビジネスロジックの追加。  
    永続化が必要ならリポジトリの定義、外部サービスとの連携が必要ならサービスの定義を追加。 
  
  2. リポジトリやサービスの実装  
    リポジトリやサービスのインターフェース定義を追加した場合、インフラストラクチャ層に実装を定義。  
  
  3. スキーマ定義  
    protoファイルでAPIのスキーマを定義。  

  4. ユースケースの定義  
    ドメインやリポジトリを用いてユースケースにビジネスロジックを定義。
  
  5. レジストリ登録  
    リポジトリ、ユースケースのインスタンスをAppState（アプリケーション全体の状態管理）に登録。  
  
  6. サーバーの定義  
    レジストリのAppStateを用いてハンドラーの定義。  
  
  7. ルーター設定の追加  
    サーバーの定義を用いてルーター設定を追加。
  
<br />
  
## 要件
・Rust: <span style="color:green">1.87</span>  
・tonic: <span style="color:green">0.13.1</span>  
・tonic-build: <span style="color:green">0.13.1</span>  
・prost: <span style="color:green">0.13.5</span>  
・prost-build: <span style="color:green">0.13.5</span>  
・prost-validate: <span style="color:green">0.2.7</span>  
・prost-validate-build: <span style="color:green">0.2.7</span>  
> <span style="color:red">※利用するバージョンによっては互換性が無い可能性があるので注意して下さい。</span>  
  
<br />
  
## ローカル開発環境構築
### 1. 環境変数ファイルをリネーム
```
cp ./.env.example ./.env
```  
  
### 2. コンテナのビルドと起動
```
docker compose build --no-cache
docker compose up -d
```  
> <span style="color:red">※テストコードを実行させる際はテスト用の環境変数ファイルを使うため、「docker compose --env-file ./.env.testing up -d」で起動すること。</span>
  
### 3. コンテナの停止・削除
```
docker compose down
```  
  
<br />
  
## コード修正後に使うコマンド
ローカルサーバー起動中に以下のコマンドを実行可能です。  
  
### 1. フォーマット修正
```
docker compose exec grpc cargo fmt
```  
  
### 2. コード解析チェック
```
docker compose exec grpc cargo clippy
```  
  
### 3. テストコードの実行
<span style="color:red">事前にテスト用環境変数を設定したローカルサーバーを起動（docker compose --env-file ./.env.testing up -d）してから以下のコマンドを使ってテストを実行して下さい</span>  
```
docker compose exec -e CARGO_TEST=testing grpc cargo test -- --nocapture --test-threads=1
```  
> ※DBのデータを同期させるため「--test-threads=1」で実行する
  
<br />
  
## protoファイルからのコード生成について  
ローカルサーバーを起動すると「build.rs」がビルドされ、target配下にprotoファイルに関するコードが生成されます。対象のprotoファイルを追加した際は、「build.rs」も修正して下さい。  
  
また、エンドポイントの仕様については、protoファイルから生成したドキュメントファイル「doc/docs.md」を確認して下さい。そしてドキュメントの修正が必要な際は以下のコマンドを実行して下さい。  
```
docker compose exec grpc protoc -I=.:../root/go/pkg/mod/github.com/envoyproxy/protoc-gen-validate@v1.2.1 --doc_out=./doc --doc_opt=markdown,docs.md ./proto/chat/chat.proto
```  
  
<br />
  
## 参考記事  
[・Rustのtonic（gRPC）でDDD（ドメイン駆動設計）構成のバックエンドAPIを開発する方法まとめ](https://rust.tomoyuki65.com/how-to-develop-api-with-ddd-using-grpc-in-rust)  
  