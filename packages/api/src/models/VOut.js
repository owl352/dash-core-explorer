module.exports = class VOut {
  value
  number
  scriptPubKeyASM

  constructor(value, number, scriptPubKeyASM) {
    this.value = value
    this.number = number
    this.scriptPubKeyASM = scriptPubKeyASM
  }

  static fromObject({ value, number, scriptPubKeyASM }) {
    return new VOut(value, number, scriptPubKeyASM)
  }
}