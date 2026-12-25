// Stands in for Apple's push service, on this computer. It reads pushes as a phone would.
import crypto from "node:crypto";
import http from "node:http";

export class PushService {
  pushes = [];
  #gone = new Set();
  #subscriptions = 0;
  #phone = crypto.createECDH("prime256v1");
  #auth = crypto.randomBytes(16);

  static async start() {
    const service = new PushService();
    service.#phone.generateKeys();
    service.server = http.createServer((request, response) => service.#take(request, response));
    await new Promise((ready) => service.server.listen(0, "localhost", ready));
    return service;
  }

  stop() {
    this.server.closeAllConnections();
    this.server.close();
  }

  /** What a phone gives the backend. Each one is another subscription. */
  subscribe() {
    this.#subscriptions += 1;
    return {
      endpoint: `http://localhost:${this.server.address().port}/${this.#subscriptions}`,
      expirationTime: null,
      keys: {
        p256dh: this.#phone.getPublicKey("base64url"),
        auth: this.#auth.toString("base64url"),
      },
    };
  }

  /** From now on, the newest subscription no longer works. */
  drop() {
    this.#gone.add(`/${this.#subscriptions}`);
  }

  async #take(request, response) {
    const chunks = [];
    for await (const chunk of request) chunks.push(chunk);
    if (this.#gone.has(request.url)) {
      response.writeHead(410).end();
      return;
    }
    this.pushes.push({
      ...JSON.parse(this.#decrypt(Buffer.concat(chunks))),
      ttl: Number(request.headers.ttl),
    });
    response.writeHead(201).end();
  }

  // RFC 8291 and RFC 8188, for a push of one record.
  #decrypt(body) {
    const salt = body.subarray(0, 16);
    const sender = body.subarray(21, 21 + body[20]);
    const sealed = body.subarray(21 + body[20]);
    const derive = (from, key, info, length) =>
      Buffer.from(crypto.hkdfSync("sha256", key, from, info, length));
    const info = Buffer.concat([Buffer.from("WebPush: info\0"), this.#phone.getPublicKey(), sender]);
    const secret = derive(this.#auth, this.#phone.computeSecret(sender), info, 32);
    const open = crypto.createDecipheriv(
      "aes-128-gcm",
      derive(salt, secret, "Content-Encoding: aes128gcm\0", 16),
      derive(salt, secret, "Content-Encoding: nonce\0", 12),
    );
    open.setAuthTag(sealed.subarray(-16));
    const text = Buffer.concat([open.update(sealed.subarray(0, -16)), open.final()]);
    // The last byte only marks the end.
    return text.subarray(0, -1).toString();
  }
}
