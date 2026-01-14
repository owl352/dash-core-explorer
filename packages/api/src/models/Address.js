module.exports = class Address {
  address
  creationHeight

  constructor(address, creationHeight) {
    this.address = address ?? null
    this.creationHeight = creationHeight ?? null
  }

  static fromRow({address, creation_height}) {
    return new Address(address, creation_height)
  }

  static fromObject({address, creationHeight}) {
    return new Address(address, creationHeight)
  }
}