import Image from "next/image";
import { readEzzeMetrics, readEzzeExampleDocuments } from "@erpx/platform-runtime-server/public/executive/ezze-demo";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import sushi from "../../../../../../../../fixtures/pos/images/ezze-salmon-wasaccio.jpg";
import { EzzeReport } from "./ezze-report";
import styles from "./ezze-demo.module.css";

export function EzzeFeedHeader() {
  return <header className={styles.banner}>
    <div className={styles.intro}>
      <p className={styles.kicker}>Ezze Sushi · Main</p>
      <h1>Restaurant feed</h1>
      <p>Updates from the kitchen, front of house, and finance.</p>
      <nav className={styles.links} aria-label="Ezze Sushi apps">
        <a className={styles.primary} href="/main/apps?view=executive">Executive report <span aria-hidden="true">↗</span></a>
        <a href="/main/people/people/directory/current">Staff directory</a>
        <a href="/main/finance">Finance</a>
      </nav>
    </div>
    <div className={styles.photo}>
      <Image src={sushi} alt="Salmon Wasaccio at Ezze Sushi" fill unoptimized priority sizes="(max-width: 720px) 100vw, 400px" />
    </div>
  </header>;
}

export async function EzzeFeedRail({ actor, host }: { actor: WorkContext; host: string | null }) {
  const metrics = await readEzzeMetrics(actor, host);
  return <aside className={`${styles.rail} ${styles.card}`} aria-labelledby="ezze-operations-heading">
    <h2 id="ezze-operations-heading">Restaurant operations</h2>
    <a href="/main/apps?view=documents">
      <strong>Review example documents</strong>
      <span>{metrics.receivableCount + metrics.payableCount} drafts</span>
    </a>
    <a href="/main/people/people/directory/current">
      <strong>Main branch roster</strong>
      <span>{metrics.staffCount} active</span>
    </a>
    <a href="/main/apps/work">Open My work <span aria-hidden="true">↗</span></a>
  </aside>;
}

export async function EzzeExecutivePage({ actor, host }: { actor: WorkContext; host: string | null }) {
  const metrics = await readEzzeMetrics(actor, host);
  return <EzzeReport initial={metrics} />;
}

const usd = new Intl.NumberFormat("en-US", { style: "currency", currency: "USD" });

export async function EzzeDocumentsPage({ actor, host }: { actor: WorkContext; host: string | null }) {
  const documents = await readEzzeExampleDocuments(actor, host);
  return <main className={styles.report}>
    <a className={styles.back} href="/main/apps">← Back to feed</a>
    <header className={styles.reportHeader}>
      <div>
        <p className={styles.kicker}>Ezze Sushi · Finance</p>
        <h1>Example documents</h1>
      </div>
      <a className={styles.primary} href="/main/finance">Open Finance</a>
    </header>
    <div className={styles.documents}>
      {documents.map(({ header, lines }) => <details className={styles.card} key={header.id}>
        <summary>
          <div><strong>{header.number}</strong><span>{header.party}</span></div>
          <div><strong>{usd.format(header.totalMinor / 100)}</strong><span>{header.status.replaceAll("_", " ")}</span></div>
        </summary>
        <p className={styles.documentDate}>
          {header.kind === "receivable" ? "Customer invoice" : "Supplier bill"} · <time dateTime={header.date}>{header.date}</time>
        </p>
        <div className={styles.documentTable}>
          <table>
            <thead><tr><th scope="col">Item</th><th scope="col">Qty</th><th scope="col">Unit price</th><th scope="col">Amount</th></tr></thead>
            <tbody>{lines.map(line => <tr key={line.description}>
              <td>{line.description}</td><td>{line.quantityMillis / 1000}</td>
              <td>{usd.format(line.unitPriceMinor / 100)}</td><td>{usd.format(line.lineTotalMinor / 100)}</td>
            </tr>)}</tbody>
          </table>
        </div>
      </details>)}
      {!documents.length && <p>No example documents are available.</p>}
    </div>
  </main>;
}
