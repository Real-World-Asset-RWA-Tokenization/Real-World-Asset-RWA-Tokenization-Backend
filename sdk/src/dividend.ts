export class DividendClient {
  constructor(
    public readonly contractId: string,
    public readonly rpcUrl: string,
    public readonly networkPassphrase: string
  ) {}

  async depositDividend(admin: string, amount: string): Promise<void> {
    return this.invoke('deposit_dividend', [admin, amount]);
  }

  async snapshot(admin: string): Promise<void> {
    return this.invoke('snapshot', [admin]);
  }

  async distribute(admin: string): Promise<void> {
    return this.invoke('distribute', [admin]);
  }

  async claim(investor: string): Promise<string> {
    return this.invoke('claim', [investor]);
  }

  async pendingDividend(investor: string): Promise<string> {
    return this.invoke('pending_dividend', [investor]);
  }

  async totalDividendDeposited(): Promise<string> {
    return this.invoke('total_dividend_deposited', []);
  }

  async totalDistributed(): Promise<string> {
    return this.invoke('total_distributed', []);
  }

  async totalUndistributed(): Promise<string> {
    return this.invoke('total_undistributed', []);
  }

  async distPerShare(): Promise<string> {
    return this.invoke('dist_per_share', []);
  }

  async totalShares(): Promise<string> {
    return this.invoke('total_shares', []);
  }

  async snapshotLedger(): Promise<number> {
    return this.invoke('snapshot_ledger', []);
  }

  async getAdmin(): Promise<string> {
    return this.invoke('get_admin', []);
  }

  async getRwaToken(): Promise<string> {
    return this.invoke('get_rwa_token', []);
  }

  private async invoke(method: string, args: any[]): Promise<any> {
    console.warn(
      `[DividendClient] Simulating ${method} call on ${this.contractId}`
    );
    return null;
  }
}
