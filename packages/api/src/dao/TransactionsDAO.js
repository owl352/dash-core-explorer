const Transaction = require("../models/Transaction");
const DashCoreRPC = require("../dashcoreRPC");
const PaginatedResultSet = require("../models/PaginatedResultSet");

module.exports = class TransactionsDAO {
  constructor(knex) {
    this.knex = knex
  }

  getTransactions = async (page, limit, order) => {
    const fromRank = (page - 1) * limit

    const subquery = this.knex('transactions')
      .select('hash', 'type', 'amount', 'block_height')
      .orderBy('block_height', order)
      .limit(limit)
      .offset(fromRank)
      .as('subquery')

    const rows = await this.knex(subquery)
      .select('subquery.hash', 'type', 'amount', 'blocks.hash as block_hash', 'blocks.height as block_height')
      .select(this.knex('transactions').count('id').limit(1).as('total_count'))
      .leftJoin('blocks', 'blocks.height', 'block_height')

    const [row] = rows

    return new PaginatedResultSet(rows.map(Transaction.fromRow), page, limit, row?.total_count)
  }

  getTransactionByHash = async (hash) => {
    let tx

    try {
      tx = await DashCoreRPC.getTransactionByHash(hash)
    } catch (e) {
      if (e.code === -5) {
        return null
      } else {
        throw e
      }
    }

    return Transaction.fromObject({
      hash: tx.txid,
      type: tx.type,
      version: tx.version,
      blockHash: tx.blockhash,
      blockHeight: tx.height,
      confirmations: tx.confirmations,
      time: new Date(tx.time * 1000),
      instantLock: tx.instantlock,
      vIn: tx.vin,
      vOut: tx.vout
    })
  }

  getTransactionsByBlockHeight = async (height, page, limit, order) => {
    const fromRank = (page - 1) * limit

    const subquery = this.knex('transactions')
      .select('hash', 'id')
      .where('block_height', '=', height)


    const rows = await this.knex
      .with('subquery', subquery)
      .select('hash', 'id')
      .select(this.knex('subquery').count('id').limit(1).as('total_count'))
      .orderBy('id', order)
      .offset(fromRank)
      .limit(limit)
      .from('subquery')
      .as('subquery_with_count')

    const [row] = rows

    const transactions = await Promise.all(rows.map(({hash}) => this.getTransactionByHash(hash)))

    return new PaginatedResultSet(transactions, page, limit, row?.total_count)
  }
}