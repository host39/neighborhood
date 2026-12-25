// The device token of the last sign-in, by username: with it, a stranger who guesses passwords
// cannot lock the person out in this browser. It opens nothing, so it stays after signing out.
// Never log it.

const deviceKey = (username: string) => `neighborhood.device.${username.toLowerCase()}`;

export function readDevice(username: string): string | undefined {
  return localStorage.getItem(deviceKey(username)) ?? undefined;
}

export function storeDevice(username: string, device: string): void {
  localStorage.setItem(deviceKey(username), device);
}
