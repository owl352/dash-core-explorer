const RpcClient = require('@dashevo/dashd-rpc/promise')
const ServiceNotAvailableError = require('./errors/ServiceNotAvailableError')

const config = {
  protocol: 'http',
  host: process.env.CORE_RPC_HOST,
  port: Number(process.env.CORE_RPC_PORT),
  user: process.env.CORE_RPC_USER,
  pass: process.env.CORE_RPC_PASSWORD
}

const rpc = new RpcClient(config)

module.exports = class DashCoreRPC {
  static async callMethod (method, args, onError = (e) => {}) {
    try {
      const { result } = await rpc[method](...args)

      return result
    } catch (e) {
      const handlerResponse = await onError(e)

      if (handlerResponse) {
        return handlerResponse
      }

      console.error(e)
      throw new ServiceNotAvailableError(e.code)
    }
  }

  static async getBlock(hash, format=1) {
    return this.callMethod('getblock',[hash, format])
  }

  static async getTransactionByHash(hash, json=1) {
    return this.callMethod('getRawTransaction',[hash, json])
  }
}