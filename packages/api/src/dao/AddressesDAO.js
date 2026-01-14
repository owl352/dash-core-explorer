const Address = require("../models/Address");
const PaginatedResultSet = require("../models/PaginatedResultSet");
module.exports = class AddressesDAO {
  constructor(knex) {
    this.knex = knex;
  }

  getAddresses = async (page, limit, order) => {
    const fromRank = (page-1)*limit

    const rows = await this.knex('addresses')
      .select('address', 'creation_height')
      .select(this.knex('addresses').count('id').as('total_count'))
      .orderBy('creation_height', order)
      .offset(fromRank)
      .limit(limit)

    const [row] = rows

    return new PaginatedResultSet(rows.map(Address.fromRow), page, limit, row?.total_count);
  }
}