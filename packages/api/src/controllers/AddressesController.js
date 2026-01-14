const AddressesDAO = require("../dao/AddressesDAO");
module.exports = class AddressesController {
  constructor(knex) {
    this.addressesDAO = new AddressesDAO(knex);
  }

  getAddresses = async (request, response) => {
    const {page = 1, limit = 10, order = 'asc'} = request.query

    const addresses = await this.addressesDAO.getAddresses(page, limit, order)

    response.send(addresses)
  }
}