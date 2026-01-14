const TransactionsDAO = require("../dao/TransactionsDAO");
module.exports = class TransactionsController {
  constructor(knex) {
    this.transactionsDAO = new TransactionsDAO(knex)
  }

  getTransactions = async (request, response) => {
    const {page = 1, limit = 10, order = 'asc'} = request.query

    const transactions = await this.transactionsDAO.getTransactions(page, limit, order)

    response.send(transactions)
  }

  getTransactionByHash = async (request, response) => {
    const {hash} = request.params

    const transaction = await this.transactionsDAO.getTransactionByHash(hash)

    if(!transaction) {
      return response.status(404).send("Transaction not found")
    }

    response.send(transaction)
  }

  getTransactionsByBlockHeight = async (request, response) => {
    const {page = 1, limit = 10, order = 'asc'} = request.query
    const {height = 1} = request.params

    if(!height || height<1) {
      return response.status(400).send("Invalid height")
    }

    const transactions = await this.transactionsDAO.getTransactionsByBlockHeight(height, page, limit, order)

    response.send(transactions)
  }
}