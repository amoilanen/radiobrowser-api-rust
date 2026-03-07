use super::MysqlConnection;
use crate::db::{DbConnection, DbConnectionWrite};
use testcontainers::runners::AsyncRunner;
use testcontainers::ContainerAsync;
use testcontainers_modules::mysql::Mysql;

struct TestDb {
    pub conn: MysqlConnection,
    // Container must stay alive for the duration of the test.
    _container: ContainerAsync<Mysql>,
}

async fn setup() -> TestDb {
    let container = Mysql::default().start().await.expect("start mysql container");
    let port = container
        .get_host_port_ipv4(3306)
        .await
        .expect("get mysql port");
    let url = format!("mysql://root@127.0.0.1:{}/test", port);

    let conn = MysqlConnection::new(&url).expect("create MysqlConnection");
    conn.do_migrations(false, false).expect("run migrations");
    seed(&conn);

    TestDb {
        conn,
        _container: container,
    }
}

/// Inserts 10 well-known radio stations and returns their assigned UUIDs.
fn seed(conn: &MysqlConnection) {
    // (name, stream_url, countrycode, language, languagecodes, tags)
    let stations: &[(&str, &str, &str, &str, &str, &str)] = &[
        (
            "BBC Radio 1",
            "https://stream.live.vc.bbcmedia.co.uk/bbc_radio_one",
            "GB",
            "english",
            "en",
            "pop,top40",
        ),
        (
            "BBC Radio 4",
            "https://stream.live.vc.bbcmedia.co.uk/bbc_radio_fourfm",
            "GB",
            "english",
            "en",
            "news,talk",
        ),
        (
            "NPR News",
            "https://npr-ice.streamguys1.com/live.mp3",
            "US",
            "english",
            "en",
            "news,public_radio",
        ),
        (
            "KEXP",
            "https://kexp-mp3-128.streamguys1.com/kexp128.mp3",
            "US",
            "english",
            "en",
            "indie,alternative",
        ),
        (
            "Radio Paradise",
            "https://stream.radioparadise.com/mp3-128",
            "US",
            "english",
            "en",
            "rock,eclectic",
        ),
        (
            "Deutschlandfunk",
            "https://st01.sslstream.dlf.de/dlf/01/128/mp3/stream.mp3",
            "DE",
            "german",
            "de",
            "news,information",
        ),
        (
            "Oe1",
            "https://oe1.orf.at/live.mp3",
            "AT",
            "german",
            "de",
            "classical,culture",
        ),
        (
            "Radio Swiss Jazz",
            "https://stream.srg-ssr.ch/rsj/mp3_128.m3u",
            "CH",
            "french",
            "fr",
            "jazz",
        ),
        (
            "FIP",
            "https://icecast.radiofrance.fr/fip-midfi.mp3",
            "FR",
            "french",
            "fr",
            "jazz,electro",
        ),
        (
            "NRK P1",
            "https://lyd.nrk.no/nrk_radio_p1_ostlandssendingen_mp3_h",
            "NO",
            "norwegian",
            "no",
            "pop,talk",
        ),
    ];

    for (name, url, cc, lang, langcodes, tags) in stations {
        conn.add_station_opt(
            Some((*name).to_string()),
            Some((*url).to_string()),
            None,
            None,
            Some((*cc).to_string()),
            None,
            None,
            Some((*lang).to_string()),
            Some((*langcodes).to_string()),
            Some((*tags).to_string()),
            None,
            None,
        )
        .unwrap_or_else(|e| panic!("seed station '{}': {}", name, e));
    }

    // Populate cache tables so methods like get_language_count() return correct values.
    let lang_map = conn
        .get_stations_multi_items("Language")
        .expect("get language multi items");
    conn.insert_to_cache(
        lang_map.iter().map(|(k, v)| (k, *v)).collect(),
        "LanguageCache",
        "LanguageName",
    )
    .expect("populate LanguageCache");

    let tag_map = conn
        .get_stations_multi_items("Tags")
        .expect("get tag multi items");
    conn.insert_to_cache(
        tag_map.iter().map(|(k, v)| (k, *v)).collect(),
        "TagCache",
        "TagName",
    )
    .expect("populate TagCache");
}

// ── countries ────────────────────────────────────────────────────────────────

#[tokio::test]
async fn test_get_countries_all() {
    let db = setup().await;
    let countries = db
        .conn
        .get_countries(None, "name".into(), false, false, 0, 100)
        .expect("get_countries");

    // 7 distinct country codes: GB, US, DE, AT, CH, FR, NO
    assert_eq!(countries.len(), 7, "expected 7 countries, got: {:?}", countries);
}

#[tokio::test]
async fn test_get_countries_filtered() {
    let db = setup().await;
    let countries = db
        .conn
        .get_countries(Some("GB".into()), "name".into(), false, false, 0, 100)
        .expect("get_countries GB");

    assert_eq!(countries.len(), 1);
    assert_eq!(countries[0].iso_3166_1, "GB");
    assert_eq!(countries[0].stationcount, 2);
}

#[tokio::test]
async fn test_get_countries_order_by_stationcount_desc() {
    let db = setup().await;
    let countries = db
        .conn
        .get_countries(None, "stationcount".into(), true, false, 0, 100)
        .expect("get_countries ordered");

    // US has 3 stations — should be first when ordering by stationcount DESC
    assert!(!countries.is_empty());
    assert_eq!(countries[0].stationcount, 3, "US should have 3 stations");
}

#[tokio::test]
async fn test_get_countries_limit() {
    let db = setup().await;
    let countries = db
        .conn
        .get_countries(None, "name".into(), false, false, 0, 3)
        .expect("get_countries limit");

    assert_eq!(countries.len(), 3);
}

#[tokio::test]
async fn test_get_countries_offset() {
    let db = setup().await;
    let all = db
        .conn
        .get_countries(None, "name".into(), false, false, 0, 100)
        .expect("all");
    let paged = db
        .conn
        .get_countries(None, "name".into(), false, false, 3, 100)
        .expect("paged");

    assert_eq!(all.len() - 3, paged.len());
}

// ── languages via get_1_n ────────────────────────────────────────────────────

#[tokio::test]
async fn test_get_languages_all() {
    let db = setup().await;
    let langs = db
        .conn
        .get_1_n("Language", None, "name".into(), false, false, 0, 100)
        .expect("get languages");

    // english, german, french, norwegian
    assert_eq!(langs.len(), 4, "expected 4 languages, got: {:?}", langs);
}

#[tokio::test]
async fn test_get_languages_english() {
    let db = setup().await;
    let langs = db
        .conn
        .get_1_n("Language", Some("english".into()), "name".into(), false, false, 0, 100)
        .expect("get english");

    assert_eq!(langs.len(), 1);
    assert_eq!(langs[0].name, "english");
    assert_eq!(langs[0].stationcount, 5); // BBC R1, BBC R4, NPR, KEXP, Radio Paradise
}

#[tokio::test]
async fn test_get_languages_german() {
    let db = setup().await;
    let langs = db
        .conn
        .get_1_n("Language", Some("german".into()), "name".into(), false, false, 0, 100)
        .expect("get german");

    assert_eq!(langs.len(), 1);
    assert_eq!(langs[0].stationcount, 2); // Deutschlandfunk + Oe1
}

// ── tags via get_1_n ─────────────────────────────────────────────────────────

#[tokio::test]
async fn test_get_tags_news() {
    let db = setup().await;
    let tags = db
        .conn
        .get_1_n("Tags", Some("news".into()), "name".into(), false, false, 0, 100)
        .expect("get news tags");

    // Tags column stores full comma-separated values: "news,talk", "news,public_radio", "news,information"
    // get_1_n groups by the raw Tags column, so we get 3 distinct groups — each with 1 station
    assert_eq!(tags.len(), 3, "expected 3 tag groups containing 'news'");
    assert!(tags.iter().all(|t| t.name.contains("news")));
    assert!(tags.iter().all(|t| t.stationcount == 1));
}

#[tokio::test]
async fn test_get_tags_jazz() {
    let db = setup().await;
    let tags = db
        .conn
        .get_1_n("Tags", Some("jazz".into()), "name".into(), false, false, 0, 100)
        .expect("get jazz tags");

    // "jazz" (Radio Swiss Jazz) and "jazz,electro" (FIP) are 2 distinct tag groups
    assert_eq!(tags.len(), 2, "expected 2 tag groups containing 'jazz'");
    assert!(tags.iter().all(|t| t.name.contains("jazz")));
    assert!(tags.iter().all(|t| t.stationcount == 1));
}

// ── stations ─────────────────────────────────────────────────────────────────

#[tokio::test]
async fn test_get_stations_by_all_count() {
    let db = setup().await;
    let stations = db
        .conn
        .get_stations_by_all("name", false, false, 0, 100)
        .expect("get_stations_by_all");

    assert_eq!(stations.len(), 10);
}

#[tokio::test]
async fn test_get_stations_by_all_pagination() {
    let db = setup().await;
    let first_half = db
        .conn
        .get_stations_by_all("name", false, false, 0, 5)
        .expect("first 5");
    let second_half = db
        .conn
        .get_stations_by_all("name", false, false, 5, 5)
        .expect("second 5");

    assert_eq!(first_half.len(), 5);
    assert_eq!(second_half.len(), 5);

    // No overlap
    let first_names: std::collections::HashSet<_> = first_half.iter().map(|s| &s.name).collect();
    let second_names: std::collections::HashSet<_> = second_half.iter().map(|s| &s.name).collect();
    assert!(first_names.is_disjoint(&second_names));
}

#[tokio::test]
async fn test_get_stations_by_all_sorted_by_name() {
    let db = setup().await;
    let stations = db
        .conn
        .get_stations_by_all("name", false, false, 0, 100)
        .expect("sorted");

    let names: Vec<_> = stations.iter().map(|s| s.name.to_lowercase()).collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted);
}

#[tokio::test]
async fn test_get_stations_by_all_hidebroken() {
    let db = setup().await;
    // All inserted stations have LastCheckOK=1 (default), so hidebroken should return all
    let visible = db
        .conn
        .get_stations_by_all("name", false, true, 0, 100)
        .expect("hidebroken");

    assert_eq!(visible.len(), 10);
}

// ── advanced search ───────────────────────────────────────────────────────────

#[tokio::test]
async fn test_get_stations_advanced_by_name() {
    let db = setup().await;
    let results = db
        .conn
        .get_stations_advanced(
            Some("BBC".into()),
            false,   // name_exact
            None, false, None, None, false, None, false, None, false, vec![],
            None, 0, 1_000_000, None, None, None, None, None, None,
            "name", false, false, 0, 100,
        )
        .expect("advanced by name");

    assert_eq!(results.len(), 2, "expected BBC Radio 1 and BBC Radio 4");
}

#[tokio::test]
async fn test_get_stations_advanced_by_countrycode() {
    let db = setup().await;
    let results = db
        .conn
        .get_stations_advanced(
            None, false,
            None, false,
            Some("US".into()),
            None, false, None, false, None, false, vec![],
            None, 0, 1_000_000, None, None, None, None, None, None,
            "name", false, false, 0, 100,
        )
        .expect("advanced by countrycode");

    assert_eq!(results.len(), 3, "expected NPR, KEXP, Radio Paradise");
}

#[tokio::test]
async fn test_get_stations_advanced_by_tag() {
    let db = setup().await;
    let results = db
        .conn
        .get_stations_advanced(
            None, false, None, false, None, None, false, None, false,
            Some("jazz".into()),
            false,  // tag_exact
            vec![],
            None, 0, 1_000_000, None, None, None, None, None, None,
            "name", false, false, 0, 100,
        )
        .expect("advanced by tag");

    assert_eq!(results.len(), 2, "expected Radio Swiss Jazz and FIP");
}

#[tokio::test]
async fn test_get_stations_advanced_by_language() {
    let db = setup().await;
    let results = db
        .conn
        .get_stations_advanced(
            None, false, None, false, None, None, false,
            Some("german".into()),
            false,  // language_exact
            None, false, vec![],
            None, 0, 1_000_000, None, None, None, None, None, None,
            "name", false, false, 0, 100,
        )
        .expect("advanced by language");

    assert_eq!(results.len(), 2, "expected Deutschlandfunk and Oe1");
}

// ── station by uuid ───────────────────────────────────────────────────────────

#[tokio::test]
async fn test_get_station_by_uuid() {
    let db = setup().await;

    // Retrieve one station and use its UUID to look it up again
    let all = db
        .conn
        .get_stations_by_all("name", false, false, 0, 1)
        .expect("get one station");
    assert_eq!(all.len(), 1);

    let uuid = all[0].stationuuid.clone();
    let found = db.conn.get_station_by_uuid(&uuid).expect("get_station_by_uuid");

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].stationuuid, uuid);
}

#[tokio::test]
async fn test_get_station_by_uuid_not_found() {
    let db = setup().await;
    let found = db
        .conn
        .get_station_by_uuid("00000000-0000-0000-0000-000000000000")
        .expect("get non-existent station");
    assert!(found.is_empty());
}

// ── count helpers ─────────────────────────────────────────────────────────────

#[tokio::test]
async fn test_station_count_working() {
    let db = setup().await;
    // All 10 seeded stations have LastCheckOK=1 by default
    let count = db.conn.get_station_count_working().expect("count working");
    assert_eq!(count, 10);
}

#[tokio::test]
async fn test_station_count_broken() {
    let db = setup().await;
    let count = db.conn.get_station_count_broken().expect("count broken");
    assert_eq!(count, 0);
}

#[tokio::test]
async fn test_country_count() {
    let db = setup().await;
    let count = db.conn.get_country_count().expect("country count");
    assert_eq!(count, 7);
}

#[tokio::test]
async fn test_language_count() {
    let db = setup().await;
    let count = db.conn.get_language_count().expect("language count");
    assert_eq!(count, 4);
}
