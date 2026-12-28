use clap::{Parser, Subcommand, ValueEnum};

#[derive(Debug, Clone, ValueEnum, Default)]
pub enum OutputFormat {
    #[default]
    Table,
    Json,
    Csv,
    Parquet,
}

#[derive(Parser)]
#[command(name = "jquants")]
#[command(about = "A CLI tool for querying the J-Quants API V2 (Japanese stock market data)")]
#[command(version)]
#[command(after_long_help = "\
Examples:
  jquants eq master                              # 全銘柄マスタ取得
  jquants eq master --code 86970                 # 特定銘柄のマスタ
  jquants eq daily --code 86970                  # 株価四本値取得
  jquants --output json eq daily --code 86970    # JSON出力（全フィールド）
  jquants --output csv --save out.csv eq master             # CSV保存
  jquants --output parquet --save out.parquet eq daily --code 86970  # Parquet保存
  jquants mkt calendar                                       # 取引カレンダー取得
  jquants fins details --code 86970                          # 財務諸表取得

Environment:
  JQUANTS_API_KEY   (required) J-Quants API key
  JQUANTS_BASE_URL  (optional) API base URL [default: https://api.jquants.com/v2]

Tip: Use --output json for full field details, --output csv for data analysis.
     Use --output parquet for columnar data analysis (requires --save).
     Pipe output to other tools: jquants eq master | head
     Use -f to select specific fields (API field names, same as JSON/CSV keys):
       jquants -f Date,Code,AdjC eq daily --code 86970")]
pub struct Cli {
    /// Output format
    #[arg(short, long, value_enum, default_value_t = OutputFormat::Table)]
    pub output: OutputFormat,

    /// Save output to file
    #[arg(
        long,
        value_name = "PATH",
        long_help = "Save output to a file (CSV/JSON/Parquet; Parquet requires this flag)"
    )]
    pub save: Option<String>,

    /// Select output fields (comma-separated)
    #[arg(
        short = 'f',
        long,
        value_name = "FIELDS",
        value_delimiter = ',',
        long_help = "Select specific output fields (comma-separated API field names, e.g. Date,Code,AdjC).\nField names match JSON/CSV/Parquet keys (not the abbreviated table headers)."
    )]
    pub fields: Option<Vec<String>>,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Equities-related API endpoints (株式)
    #[command(name = "eq")]
    #[command(after_long_help = "\
Examples:
  jquants eq master                           # 全銘柄マスタ取得
  jquants eq master --code 86970              # 特定銘柄のマスタ
  jquants eq daily --code 86970               # 株価四本値取得
  jquants eq daily --date 2026-03-14          # 特定日の全銘柄四本値
  jquants eq am                               # 前場四本値取得
  jquants eq minute --code 27800              # 分足データ取得
  jquants eq earnings-calendar                # 決算発表予定日取得
  jquants eq investor-types --section TSEPrime  # 投資部門別売買状況
  jquants eq trades --date 2025-12 --download   # 株価ティックダウンロード
  jquants eq valuation --code 86970             # バリュエーション指標
  jquants eq valuation --date 2026-03-14        # 特定日の全銘柄バリュエーション指標")]
    Equities {
        #[command(subcommand)]
        command: EquitiesCommands,
    },
    /// Markets-related API endpoints (市場)
    #[command(name = "mkt")]
    #[command(after_long_help = "\
Examples:
  jquants mkt breakdown --code 27800          # 売買内訳取得
  jquants mkt margin-alert --code 13260       # 日々公表信用取引残高
  jquants mkt margin-interest --code 27800    # 信用取引残高
  jquants mkt calendar                        # 取引カレンダー
  jquants mkt short-ratio --s33 0050          # 業種別空売り比率 (--s33 は業種コード、--code ではない)
  jquants mkt short-sale-report --code 13660  # 空売り残高報告")]
    Markets {
        #[command(subcommand)]
        command: MarketsCommands,
    },
    /// Bulk download API endpoints
    #[command(after_long_help = "\
Examples:
  jquants bulk list                                     # ダウンロード可能ファイル一覧
  jquants bulk list --endpoint /equities/bars/daily     # エンドポイントでフィルタ
  jquants bulk get --key \"path/to/file.gz\"            # キー指定でURL取得
  jquants bulk get --endpoint /equities/bars/daily --date 2026-03  # エンドポイント+日付
  jquants bulk get --key \"path/to/file.gz\" --download  # ファイルダウンロード

Note: --key と --endpoint+--date は排他。--key は bulk list で確認したキーを使用。")]
    Bulk {
        #[command(subcommand)]
        command: BulkCommands,
    },
    /// Derivatives-related API endpoints (デリバティブ)
    #[command(name = "deriv")]
    #[command(after_long_help = "\
Examples:
  jquants deriv options-225 --date 2021-09-01            # 日経225オプション
  jquants deriv futures --date 2021-09-01                # 先物四本値
  jquants deriv futures --date 2021-09-01 --category TOPIXF  # 商品区分でフィルタ
  jquants deriv options --date 2021-09-01                # オプション四本値
  jquants deriv options --date 2021-09-01 --category TOPIXE  # 商品区分でフィルタ")]
    Derivatives {
        #[command(subcommand)]
        command: DerivativesCommands,
    },
    /// EDINET-related API endpoints (EDINET書類由来データ)
    #[command(name = "edinet")]
    #[command(after_long_help = "\
Examples:
  jquants edinet major-shareholders --code 86970              # 大株主状況（有報）
  jquants edinet cross-shareholdings --edinet-code E02367     # 政策保有株式（有報）
  jquants edinet large-volume-shareholders --date 2026-07-01  # 指定日提出の大量保有報告書
  jquants edinet major-shareholders                           # API実行日提出分の一覧

Note: いずれも Standard プラン以上。--edinet-code と --code の同時指定は不可。
      ネスト項目（Hldrs / Report 等）はテーブル表示では件数に略される。--output json で完全表示。
      指定なしの全件取得は提出が多い日にデータ量が大きくなるため、--date や --code での絞り込みを推奨。")]
    Edinet {
        #[command(subcommand)]
        command: EdinetCommands,
    },
    /// Fins-related API endpoints (財務)
    #[command(name = "fins")]
    #[command(after_long_help = "\
Examples:
  jquants fins details --code 86970             # 財務諸表取得
  jquants --output json fins details --code 86970  # JSON出力で FS フィールドを完全表示
  jquants fins dividend --code 27800            # 配当金情報取得
  jquants fins summary --code 86970             # 財務情報サマリー取得

Note: fins details の FS フィールドはテーブル表示では \"N items\" と略される。
      完全な財務諸表データは --output json で取得。")]
    Fins {
        #[command(subcommand)]
        command: FinsCommands,
    },
    /// Indices-related API endpoints (指数)
    #[command(name = "idx")]
    #[command(after_long_help = "\
Examples:
  jquants idx daily-topix                                     # TOPIX指数四本値
  jquants idx daily-topix --from 2021-09-01 --to 2021-09-07  # 期間でフィルタ
  jquants idx daily --code 0028                               # 指数コード指定
  jquants idx daily --date 2021-09-07                         # 日付でフィルタ")]
    Indices {
        #[command(subcommand)]
        command: IndicesCommands,
    },
    /// TDnet/適時開示 API endpoints (適時開示)
    #[command(name = "td")]
    #[command(after_long_help = "\
Examples:
  jquants td list --date 2025-04-01        # 指定日の適時開示一覧
  jquants td list --code 86970             # 銘柄コード指定（過去5年）
  jquants td list --code 86970 --from 2025-01-01 --to 2025-03-31  # 期間指定")]
    Td {
        #[command(subcommand)]
        command: TdCommands,
    },
    /// Show API response schema
    #[command(
        long_about = "Show API response schema for endpoints (エンドポイントのスキーマ情報)"
    )]
    #[command(after_long_help = "\
Examples:
  jquants schema                         # 全エンドポイント一覧
  jquants schema eq.daily                # 株価四本値のフィールド詳細
  jquants --output json schema eq.daily  # JSON出力")]
    Schema {
        /// エンドポイントキー（例: eq.daily, mkt.breakdown）。省略で一覧表示
        endpoint: Option<String>,
    },
    /// AI agent skill file management
    Skills {
        #[command(subcommand)]
        command: SkillsCommands,
    },
    /// シェル補完の設定
    #[command(name = "completion")]
    Completion {
        /// 補完スクリプトを生成するシェル（省略時: 自動検出してrcファイルに設定を追加）
        shell: Option<clap_complete::Shell>,
    },
    /// Log in and save API key
    #[command(
        long_about = "Log in via Cognito OAuth2 PKCE and save API key to ~/.config/jquants/credentials.json"
    )]
    #[command(after_long_help = "\
Environment (optional overrides):
  COGNITO_DOMAIN      Cognito Hosted UI domain [built-in default]
  COGNITO_CLIENT_ID   Cognito app client ID [built-in default]
  COGNITO_SCOPES      OAuth2 scopes [default: openid]

After login, the saved API key is used automatically as x-api-key header.")]
    Login,
    /// Log out and remove credentials
    #[command(
        long_about = "Log out via Cognito session clear and remove saved credentials from ~/.config/jquants/credentials.json"
    )]
    #[command(after_long_help = "\
Environment (optional overrides):
  COGNITO_DOMAIN      Cognito Hosted UI domain [built-in default]
  COGNITO_CLIENT_ID   Cognito app client ID [built-in default]

Note: A browser window will open to clear the Cognito session.
      Local credentials (~/.config/jquants/credentials.json) are removed even if the browser step fails.")]
    Logout,
}

#[derive(Subcommand)]
pub enum EquitiesCommands {
    /// Fetch stock master data
    Master {
        /// Stock code
        #[arg(long)]
        code: Option<String>,

        /// Date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,
    },
    /// Fetch morning session (AM) bar data
    Am {
        /// Stock code
        #[arg(long)]
        code: Option<String>,
    },
    /// Fetch minute bar data (分足)
    Minute {
        /// Stock code
        #[arg(long)]
        code: Option<String>,

        /// Date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,

        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        from: Option<String>,

        /// End date (YYYY-MM-DD)
        #[arg(long)]
        to: Option<String>,
    },
    /// Fetch daily bar data (株価四本値)
    #[command(long_about = "\
Fetch daily bar data (株価四本値)

時価総額は含みません。時価総額は eq valuation の MktCap を使用してください。")]
    Daily {
        /// Stock code
        #[arg(long)]
        code: Option<String>,

        /// Date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,

        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        from: Option<String>,

        /// End date (YYYY-MM-DD)
        #[arg(long)]
        to: Option<String>,
    },
    /// Fetch valuation indicators (バリュエーション指標)
    #[command(long_about = "\
日次のバリュエーション指標を取得します (EPS/FwdEPS/BPS/ROE/FwdROE/PER/FwdPER/PBR/MktCap)。

--code または --date のいずれかの指定が必須です。

注意:
  ROE/FwdROE は小数で収録されます（0.2310 は 23.1% を表します）。パーセントではありません。
  MktCap は百万円単位で、自己株式を控除した株式数 × 当日終値で算出します。
  ETF・ETN・優先出資証券など算出対象外の銘柄は、データ行は返りますが指標が null になります。")]
    // --code と --date の併用は仕様上有効なため multiple(true) とする
    #[command(group = clap::ArgGroup::new("query").required(true).multiple(true))]
    Valuation {
        /// Stock code
        #[arg(long, group = "query")]
        code: Option<String>,

        /// Date (YYYY-MM-DD)
        #[arg(long, group = "query")]
        date: Option<String>,

        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        from: Option<String>,

        /// End date (YYYY-MM-DD)
        #[arg(long)]
        to: Option<String>,
    },
    /// Fetch earnings calendar (決算発表予定日)
    #[command(name = "earnings-calendar")]
    EarningsCalendar {},
    /// Fetch tick data (株価ティック)
    #[command(long_about = "Fetch tick data (株価ティック) via bulk download")]
    Trades {
        /// Date (YYYY-MM-DD, YYYY-MM)
        #[arg(long)]
        date: Option<String>,

        /// Download the file to current directory
        #[arg(long)]
        download: bool,
    },
    /// Fetch investor type data (投資部門別)
    #[command(long_about = "Fetch investor type trading data (投資部門別売買状況)")]
    #[command(name = "investor-types")]
    InvestorTypes {
        /// Section (e.g., TSEPrime)
        #[arg(long)]
        section: Option<String>,

        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        from: Option<String>,

        /// End date (YYYY-MM-DD)
        #[arg(long)]
        to: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum MarketsCommands {
    /// Fetch trading breakdown data (売買内訳)
    Breakdown {
        /// Stock code
        #[arg(long)]
        code: Option<String>,

        /// Date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,

        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        from: Option<String>,

        /// End date (YYYY-MM-DD)
        #[arg(long)]
        to: Option<String>,
    },
    /// Fetch margin alert data (信用取引残高)
    #[command(long_about = "Fetch daily margin alert data (日々公表信用取引残高)")]
    #[command(name = "margin-alert")]
    MarginAlert {
        /// Stock code
        #[arg(long)]
        code: Option<String>,
        /// Date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,
        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        from: Option<String>,
        /// End date (YYYY-MM-DD)
        #[arg(long)]
        to: Option<String>,
    },
    /// Fetch margin interest data (信用取引残高)
    #[command(
        long_about = "Fetch daily margin interest data (信用取引残高). Daily data is available from 2026-09-25; earlier data is weekly (as of the last business day of each week). Either --code, --date, or --published-date is required. Table output shows PubDate/Date/Code/IssType and the six share-quantity fields; use --output json/csv or --fields for the value (*Val) fields."
    )]
    #[command(name = "margin-interest")]
    // --code と --date / --published-date の併用は仕様上有効なため multiple(true) とする
    #[command(group = clap::ArgGroup::new("query").required(true).multiple(true))]
    MarginInterest {
        /// Stock code
        #[arg(long, group = "query")]
        code: Option<String>,
        /// Date (YYYY-MM-DD, application date)
        #[arg(long, group = "query")]
        date: Option<String>,
        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        from: Option<String>,
        /// End date (YYYY-MM-DD)
        #[arg(long)]
        to: Option<String>,
        /// Published date (YYYY-MM-DD). Cannot be combined with --date/--from/--to
        #[arg(long, group = "query", conflicts_with_all = ["date", "from", "to"])]
        published_date: Option<String>,
    },
    /// Fetch trading calendar (営業日・休業日)
    Calendar {
        /// Holiday division (休日区分: 0=非営業日, 1=営業日, 2=東証半日立会日, 3=非営業日(祝日取引あり))
        #[arg(long)]
        hol_div: Option<String>,

        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        from: Option<String>,

        /// End date (YYYY-MM-DD)
        #[arg(long)]
        to: Option<String>,
    },
    /// Fetch short-selling ratio (空売り比率)
    #[command(long_about = "Fetch sector short-selling ratio data (業種別空売り比率)")]
    #[command(name = "short-ratio")]
    #[command(after_long_help = "\
Note: フィルタには --code ではなく --s33 (33業種コード) を使用。
      例: 0050=水産・農林業, 3050=食料品, 9050=サービス業

Examples:
  jquants mkt short-ratio --s33 0050           # 業種コード指定
  jquants mkt short-ratio --date 2022-10-25    # 日付指定")]
    ShortRatio {
        /// 33-sector code (e.g., 0050)
        #[arg(long)]
        s33: Option<String>,

        /// Date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,

        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        from: Option<String>,

        /// End date (YYYY-MM-DD)
        #[arg(long)]
        to: Option<String>,
    },
    /// Fetch short sale report (空売り残高報告)
    #[command(long_about = "Fetch short sale report data (空売り残高報告)")]
    #[command(name = "short-sale-report")]
    #[command(after_long_help = "\
Note: --disc-date は公表日、--calc-date は計算日（異なる概念）。
      通常は --disc-date を使用。--calc-date は公表日の1〜数日前の日付。

Examples:
  jquants mkt short-sale-report --code 13660            # 銘柄コード指定
  jquants mkt short-sale-report --disc-date 2024-08-01  # 公表日指定
  jquants mkt short-sale-report --calc-date 2024-07-31  # 計算日指定")]
    ShortSaleReport {
        /// Stock code (e.g., 13660)
        #[arg(long)]
        code: Option<String>,
        /// Disclosure date (YYYY-MM-DD)
        #[arg(long)]
        disc_date: Option<String>,
        /// Disclosure date from (YYYY-MM-DD)
        #[arg(long)]
        disc_date_from: Option<String>,
        /// Disclosure date to (YYYY-MM-DD)
        #[arg(long)]
        disc_date_to: Option<String>,
        /// Calculation date (YYYY-MM-DD)
        #[arg(long)]
        calc_date: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum DerivativesCommands {
    /// Fetch Nikkei 225 options (日経225OP)
    #[command(long_about = "Fetch Nikkei 225 options daily bar data (日経225オプション四本値)")]
    #[command(name = "options-225")]
    Options225 {
        /// Date (YYYY-MM-DD, required)
        #[arg(long)]
        date: Option<String>,
    },
    /// Fetch futures daily bar data (先物四本値)
    Futures {
        /// Product category (商品区分)
        #[arg(long)]
        category: Option<String>,

        /// Date (YYYY-MM-DD, required)
        #[arg(long)]
        date: Option<String>,

        /// Contract flag (中心限月フラグ)
        #[arg(long)]
        contract_flag: Option<String>,
    },
    /// Fetch options daily bar data (オプション四本値)
    Options {
        /// Product category (商品区分)
        #[arg(long)]
        category: Option<String>,

        /// Underlying code (対象銘柄コード)
        #[arg(long)]
        code: Option<String>,

        /// Date (YYYY-MM-DD, required)
        #[arg(long)]
        date: Option<String>,

        /// Contract flag (中心限月フラグ)
        #[arg(long)]
        contract_flag: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum EdinetCommands {
    /// Fetch major shareholders from annual reports (大株主状況)
    #[command(name = "major-shareholders")]
    #[command(group = clap::ArgGroup::new("issuer").multiple(false))]
    MajorShareholders {
        /// EDINET code (e.g. E03814)
        #[arg(long, group = "issuer")]
        edinet_code: Option<String>,

        /// Stock code
        #[arg(long, group = "issuer")]
        code: Option<String>,

        /// Submission date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,
    },
    /// Fetch cross-shareholdings from annual reports (政策保有株式)
    #[command(name = "cross-shareholdings")]
    #[command(group = clap::ArgGroup::new("issuer").multiple(false))]
    CrossShareholdings {
        /// EDINET code (e.g. E02367)
        #[arg(long, group = "issuer")]
        edinet_code: Option<String>,

        /// Stock code
        #[arg(long, group = "issuer")]
        code: Option<String>,

        /// Submission date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,
    },
    /// Fetch large volume holding reports (大量保有報告書)
    #[command(name = "large-volume-shareholders")]
    #[command(group = clap::ArgGroup::new("issuer").multiple(false))]
    LargeVolumeShareholders {
        /// Issuer EDINET code (e.g. E03814)
        #[arg(long, group = "issuer")]
        edinet_code: Option<String>,

        /// Issuer stock code
        #[arg(long, group = "issuer")]
        code: Option<String>,

        /// Submission date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum FinsCommands {
    /// Fetch financial statements (財務諸表)
    #[command(long_about = "Fetch financial statements (BS/PL/CF) (財務諸表)")]
    #[command(after_long_help = "\
Note: FS フィールドはテーブル表示では \"N items\" と略される。
      完全な財務諸表データ（BS/PL/CF）を取得するには --output json を使用。
      --cursor を使うと前回取得以降の差分のみ取得できる（レスポンスの cursor を次回の --cursor に指定）。

Examples:
  jquants fins details --code 86970                # テーブル表示
  jquants --output json fins details --code 86970  # 完全な財務データをJSON出力
  jquants fins details --date 2022-01-05           # 日付指定
  jquants fins details --date 2022-01-05 --cursor eyJ...  # 差分取得")]
    Details {
        /// Stock code
        #[arg(long)]
        code: Option<String>,

        /// Disclosure date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,

        /// Cursor for differential fetching (差分取得用カーソル)
        #[arg(long)]
        cursor: Option<String>,
    },
    /// Fetch dividend data (配当金情報)
    Dividend {
        /// Stock code
        #[arg(long)]
        code: Option<String>,

        /// Date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,

        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        from: Option<String>,

        /// End date (YYYY-MM-DD)
        #[arg(long)]
        to: Option<String>,
    },
    /// Fetch earnings announcement dates (決算発表予定日)
    #[command(name = "earnings-date")]
    #[command(long_about = "Fetch earnings announcement dates (決算発表予定日)")]
    #[command(after_long_help = "\
Note: code / date / scheduled_date のいずれか1つの指定が必須（2つ以上の同時指定は不可）。
      予定日が未定の場合、SchDate は空文字で返る。

Examples:
  jquants fins earnings-date --code 86970                 # 銘柄の予定日公表履歴
  jquants fins earnings-date --date 2026-06-03            # 指定日に公表・変更された全銘柄の予定日
  jquants fins earnings-date --scheduled-date 2026-08-05  # 指定日を現在有効な予定日とする全銘柄")]
    #[command(group = clap::ArgGroup::new("query").required(true).multiple(false))]
    EarningsDate {
        /// Stock code
        #[arg(long, group = "query")]
        code: Option<String>,

        /// Publication date (YYYY-MM-DD)
        #[arg(long, group = "query")]
        date: Option<String>,

        /// Scheduled announcement date (YYYY-MM-DD)
        #[arg(long, group = "query")]
        scheduled_date: Option<String>,
    },
    /// Fetch financial summary (財務情報サマリー)
    #[command(after_long_help = "\
Note: --cursor を使うと前回取得以降の差分のみ取得できる（レスポンスの cursor を次回の --cursor に指定）。

Examples:
  jquants fins summary --date 2025-01-06           # 日付指定
  jquants fins summary --code 86970                # 銘柄指定
  jquants fins summary --date 2025-01-06 --cursor eyJ...  # 差分取得")]
    Summary {
        /// Stock code
        #[arg(long)]
        code: Option<String>,
        /// Disclosure date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,

        /// Cursor for differential fetching (差分取得用カーソル)
        #[arg(long)]
        cursor: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum IndicesCommands {
    /// Fetch TOPIX daily bar data (TOPIX指数四本値)
    #[command(name = "daily-topix")]
    DailyTopix {
        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        from: Option<String>,
        /// End date (YYYY-MM-DD)
        #[arg(long)]
        to: Option<String>,
    },
    /// Fetch indices daily bar data (指数四本値)
    Daily {
        /// Index code
        #[arg(long)]
        code: Option<String>,

        /// Date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,

        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        from: Option<String>,

        /// End date (YYYY-MM-DD)
        #[arg(long)]
        to: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum TdCommands {
    /// Fetch TDnet disclosure index (適時開示インデックス一覧)
    #[command(
        long_about = "Fetch TDnet disclosure index list (適時開示インデックス情報一覧取得). Requires TDnet add-on."
    )]
    #[command(after_long_help = "\
Note: --date と --code はいずれか一方を指定。--from/--to は --code との組み合わせで使用。
      --disc-items はカンマ区切りで複数の公開項目コードをAND条件で指定可能。

Examples:
  jquants td list --date 2025-04-01
  jquants td list --code 86970 --from 2025-01-01 --to 2025-03-31
  jquants td list --date 2025-04-01 --disc-items 11101")]
    List {
        /// Disclosure date (YYYYMMDD or YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,

        /// Stock code (e.g., 86970 or 8697)
        #[arg(long)]
        code: Option<String>,

        /// Start date (YYYY-MM-DD, use with --code)
        #[arg(long)]
        from: Option<String>,

        /// End date (YYYY-MM-DD, use with --code)
        #[arg(long)]
        to: Option<String>,

        /// Disclosure item codes, comma-separated AND filter (公開項目コード)
        #[arg(long)]
        disc_items: Option<String>,

        /// Cursor for pagination (ページネーション用カーソル)
        #[arg(long)]
        cursor: Option<String>,
    },
    /// Fetch TDnet disclosure file download URLs (適時開示ファイルURL取得)
    #[command(
        long_about = "Fetch download URLs for TDnet disclosure files (PDF/XBRL). URLs expire in 15 minutes. Requires TDnet add-on."
    )]
    #[command(after_long_help = "\
Note: --disc-no は必須。生成されたURLの有効期限は15分。
      --docs で取得するファイル種類を絞り込み可能（g=PDF全文/s=サマリPDF/x=XBRL）。
      --download でファイルを直接ダウンロード（pdf_<discNo>.pdf 等のファイル名で保存）。

Examples:
  jquants td files --disc-no 20250401130100
  jquants td files --disc-no 20250401130100 --docs g
  jquants td files --disc-no 20250401130100 --download
  jquants td files --disc-no 20250401130100 --docs g --download
  jquants --output json td files --disc-no 20250401130100")]
    Files {
        /// Disclosure number (14-digit, required)
        #[arg(long, required = true)]
        disc_no: String,

        /// File type filter (g=PDF全文, s=サマリPDF, x=XBRL)
        #[arg(long)]
        docs: Option<String>,

        /// Download files directly (ファイルを直接ダウンロード)
        #[arg(long)]
        download: bool,
    },
    /// Fetch TDnet bulk CSV download URL (適時開示一括ダウンロード)
    #[command(
        long_about = "Fetch download URL for bulk TDnet disclosure CSV (past 5 years, gzip). URL expires in 15 minutes. Requires TDnet add-on."
    )]
    #[command(after_long_help = "\
Note: パラメータ不要。生成されたURLの有効期限は15分。
      CSVには DiscNo/Code/Name/DiscDate/DiscTime/Title/DiscStatus/RevNo/DiscItems/Docs が含まれる。
      --download でCSVファイルを直接ダウンロード。

Examples:
  jquants td bulk
  jquants --output json td bulk
  jquants td bulk --download")]
    Bulk {
        /// Download CSV file directly (CSVファイルを直接ダウンロード)
        #[arg(long)]
        download: bool,
    },
}

#[derive(Subcommand)]
pub enum SkillsCommands {
    /// Install AI agent skill file
    #[command(long_about = "Install AI agent skill file (SKILL.md) to the specified directory")]
    Add {
        /// Target directory
        #[arg(long, default_value = ".")]
        dir: String,
    },
}

#[derive(Subcommand)]
pub enum BulkCommands {
    /// Fetch bulk download URL
    #[command(long_about = "Fetch bulk download URL (ファイルダウンロード用URL取得)")]
    Get {
        /// File key from /bulk/list
        #[arg(long)]
        key: Option<String>,

        /// Endpoint name
        #[arg(long)]
        endpoint: Option<String>,

        /// Date (YYYY-MM-DD, YYYYMMDD, YYYY-MM, YYYYMM)
        #[arg(long)]
        date: Option<String>,

        /// Download the file to current directory
        #[arg(long)]
        download: bool,
    },
    /// List bulk downloadable files
    #[command(long_about = "List bulk downloadable files (ダウンロード可能ファイル一覧取得)")]
    List {
        /// Endpoint name
        #[arg(long)]
        endpoint: Option<String>,

        /// Date (YYYY-MM-DD, YYYYMMDD, YYYY-MM, YYYYMM)
        #[arg(long)]
        date: Option<String>,

        /// Start date
        #[arg(long)]
        from: Option<String>,

        /// End date
        #[arg(long)]
        to: Option<String>,
    },
}
