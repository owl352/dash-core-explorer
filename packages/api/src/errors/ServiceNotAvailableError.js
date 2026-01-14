class ServiceNotAvailableError extends Error {
  constructor(code) {
    super();
    this.code = code
  }
}

module.exports = ServiceNotAvailableError
