const Fastify = require('fastify')
const metricsPlugin = require('fastify-metrics')
const cors = require('@fastify/cors')
const schemaTypes = require('./schemas')
const Routes = require('./routes')
const ServiceNotAvailableError = require("./errors/ServiceNotAvailableError");
const BlocksController = require("./controllers/BlocksController");
const {getKnex} = require("./utils");
const TransactionsController = require("./controllers/TransactionsController");
const AddressesController = require("./controllers/AddressesController");

function errorHandler(err, req, reply) {
  if (err instanceof ServiceNotAvailableError) {
    return reply.status(503).send({error: 'Dashcore backend is not available'})
  }

  console.error(err)
  reply.status(500)

  reply.send({error: err.message})
}

let knex
let fastify

module.exports = {
  start: async () => {
    fastify = Fastify()

    await fastify.register(cors, {
      // put your options here
    })

    await fastify.register(metricsPlugin, {
      endpoint: '/metrics'
    })

    schemaTypes.forEach(schema => fastify.addSchema(schema))

    knex = getKnex()

    const blocksController = new BlocksController(knex)
    const transactionsController = new TransactionsController(knex)
    const addressesController = new AddressesController(knex)

    Routes({
      fastify,
      blocksController,
      transactionsController,
      addressesController,
    })

    fastify.setErrorHandler(errorHandler)

    await fastify.ready()

    return fastify
  },
  stop: async () => {
    console.log('Server stopped')

    await fastify.close()
    await knex.destroy()
  },
  listen: async (server) => {
    server.listen({
      host: '0.0.0.0',
      port: 3005,
      listenTextResolver: (address) => console.log(`Dash Core Explorer API listening on ${address}`)
    })
  }
}