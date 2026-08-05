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
    return this.simulate('pending_dividend', [investor]);
  }

  // Queries
  async totalDividendDeposited(): Promise<string> {
    return this.simulate('total_dividend_deposited', []);
  }
  async totalDistributed(): Promise<string> {
    return this.simulate('total_distributed', []);
  }
  async totalUndistributed(): Promise<string> {
    return this.simulate('total_undistributed', []);
  }
  async distPerShare(): Promise<string> {
    return this.simulate('dist_per_share', []);
  }
  async totalSnapshot(): Promise<string> {
    return this.simulate('total_snapshot', []);
  }
  async snapshotCount(): Promise<number> {
    return this.simulate('snapshot_count', []);
  }
  async snapshotLedger(): Promise<number> {
    return this.simulate('snapshot_ledger', []);
  }
  async getAdmin(): Promise<string> {
    return this.simulate('get_admin', []);
  }
  async getRwaToken(): Promise<string> {
    return this.simulate('get_rwa_token', []);
  }

  private async simulate(method: string, _args: any[]): Promise<any> {
    console.warn(`[DividendClient] Simulating ${method} on ${this.contractId}`);
    return null;
  }
  private async invoke(method: string, _args: any[]): Promise<any> {
    console.warn(`[DividendClient] Invoking ${method} on ${this.contractId}`);
    return null;
  }
}
