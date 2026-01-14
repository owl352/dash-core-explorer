module.exports = class Block {
  height
  hash
  version
  timestamp
  txCount
  size
  creditPoolBalance
  txs
  difficulty
  merkleRoot
  previousBlockHash
  nonce
  confirmations

  constructor(height, hash, version, timestamp, txCount, size, creditPoolBalance, txs, difficulty, merkleRoot, previousBlockHash, nonce, confirmations) {
    this.height = height ?? null
    this.hash = hash ?? null
    this.version = version ?? null
    this.timestamp = timestamp ?? null
    this.txCount = txCount ?? null
    this.size = size ?? null
    this.creditPoolBalance = creditPoolBalance ?? null
    this.txs = txs ?? null
    this.difficulty = difficulty ?? null
    this.merkleRoot = merkleRoot
    this.previousBlockHash = previousBlockHash ?? null
    this.nonce = nonce ?? null
    this.confirmations = confirmations ?? null
  }

  static fromRow({height, hash, version, timestamp, txs_count, block_size, credit_pool_balance}) {
    return new Block(height, hash, version, timestamp, txs_count, block_size, credit_pool_balance)
  }

  static fromObject({height, hash, version, timestamp, txCount, size, creditPoolBalance, txs, difficulty, merkleRoot, previousBlockHash, nonce, confirmations}) {
    return new Block(height, hash, version, timestamp, txCount, size, creditPoolBalance, txs, difficulty, merkleRoot, previousBlockHash, nonce, confirmations)
  }
}