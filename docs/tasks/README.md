# MML タスクDAG

[mizar-evo-mml-dag.json](mizar-evo-mml-dag.json) は、本体の[固定版の依存表](https://github.com/aabaa/mizar-evo/blob/ad154d4f613b58c78e0ab0e9d443c35d75058ed1/doc/design/phase4/dag.tsv)からMML担当の行を抜き出した計画です。作業から前提に辺を張り、`phase` で実装と検証を区別します。外部ノードは本体側の前提への参照であり、MML側で重複して起票・実行しません。G3はFormal側のため対象外です。

進捗・判断・証跡は [MML #3](https://github.com/aabaa/mizar-evo-mml/issues/3) を参照します。[最初の100記事の資料](../../doc/design/first100.md)は原典・試行結果の資料で、ジョブ台帳ではありません。計画の変更はGitHub PRでレビューし、依存元が更新された場合だけ固定版を更新します。

このファイルは実行入力・実行記録・承認ではありません。限定試行はG2達成や一括移植の許可を意味しません。
