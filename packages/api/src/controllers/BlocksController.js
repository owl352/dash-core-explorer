const BlocksDAO = require("../dao/BlocksDAO");

module.exports = class BlocksController {
  constructor(knex) {
    this.blocksDAO = new BlocksDAO(knex)
  }

  getBlocks = async (request, response) => {
    const {page = 1, limit = 10, order = 'asc'} = request.query

    const blocks = await this.blocksDAO.getBlocks(page, limit, order)

    response.send(blocks)
  }

  getBlockByHash = async (request, response) => {
    const {hash} = request.params

    const block = await this.blocksDAO.getBlockByHash(hash)

    if(!block) {
      return response.status(404).send({error: 'Block not found'})
    }

    response.send(block)
  }
}