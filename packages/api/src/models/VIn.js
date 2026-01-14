module.exports = class VIn {
  txId
  vOut
  sequence
  scriptSigASM

  constructor(txId, vOut, sequence, scriptSigASM) {
    this.txId = txId ?? null
    this.vOut = vOut ?? null
    this.sequence = sequence ?? null
    this.scriptSigASM = scriptSigASM ?? null
  }

  static fromObject({txId, vOut, sequence, scriptSigASM}) {
    return new VIn(txId, vOut, sequence, scriptSigASM)
  }
}