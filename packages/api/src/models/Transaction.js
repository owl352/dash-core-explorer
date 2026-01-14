const VIn = require('./VIn');
const VOut = require('./VOut');
const {Script} = require('dash-core-sdk/dist/src/types/Script');

module.exports = class Transaction {
  hash
  type
  blockHeight
  blockHash
  amount
  version
  vIn
  vOut
  confirmations
  instantLock

  constructor(hash, type, blockHeight, blockHash, amount, version, vIn, vOut, confirmations, instantLock) {
    this.hash = hash ?? null
    this.type = type ?? null
    this.blockHeight = blockHeight ?? null
    this.blockHash = blockHash ?? null
    this.amount = amount ?? null
    this.version = version ?? null
    this.vIn = vIn ?? null
    this.vOut = vOut ?? null
    this.confirmations = confirmations ?? null
    this.instantLock = instantLock ?? null
  }

  static fromRow({hash, type, amount, block_height, block_hash}) {
    return new Transaction(hash, type, block_height, block_hash, amount)
  }

  static fromObject({hash, type, blockHeight, blockHash, amount, version, vIn, vOut, confirmations, instantLock}) {
    let normalVIn
    let normalVOut

    if(vIn) {
      normalVIn = vIn.map((input)=>{
        return VIn.fromObject({
          txId: input.txid,
          vOut: input.vout,
          scriptSigASM: Script.fromHex(input.scriptSig?.hex??"").ASMString(),
          sequence: input.sequence,
        })
      })
    }

    if(vOut){
      normalVOut = vOut.map((output)=>{
        return VOut.fromObject({
          value: output.valueSat.toString(),
          n: output.n,
          scriptPubKeyASM: Script.fromHex(output.scriptPubKey?.hex??"").ASMString(),
        })
      })
    }

    return new Transaction(hash, type, blockHeight, blockHash, amount, version, normalVIn, normalVOut, confirmations, instantLock)
  }
}