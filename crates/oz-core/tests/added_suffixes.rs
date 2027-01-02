//! Words for the suffixes in `suffix-tables/late-entries.toml` and the irregular forms in
//! `suffix-tables/irregular-forms.toml`, in default mode with the built-in root list.
//!
//! None of these words is in the held-out test set (`data/heldout/`), except `kendini` and
//! `kendisine`, which come straight from the grammar, and some short, common words of the second
//! round: `evin`, `altında`, and the guard words `genci`, `ağacı`, `amacı`, `için` and `altın`.
//! Each test also has guard words: words that only end like the new suffix and must stay whole.
#![cfg(feature = "dict")]

use oz_core::Stemmer;

fn check(pairs: &[(&str, &str)]) {
    let stemmer = Stemmer::default();
    let wrong: Vec<String> = pairs
        .iter()
        .filter_map(|&(word, want)| {
            let got = stemmer.stem(word);
            (got != want).then(|| format!("{word}: got {got}, want {want}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn participle_dik_before_a_vowel() {
    check(&[
        ("yazdığı", "yaz"),
        ("yaptığım", "yap"),
        ("uyandığımda", "uyan"),
        ("attığı", "at"),
        ("yaşadığımız", "yaşa"),
        ("kurduğu", "kur"),
        ("gördüğü", "gör"),
        // nouns that end in the same letters
        ("kördüğüm", "kördüğüm"),
        ("antepfıstığı", "antepfıstığı"),
    ]);
}

#[test]
fn ability_abil() {
    check(&[
        ("yapabilirsiniz", "yap"),
        ("edebilirim", "et"),
        ("kalabildi", "kal"),
        ("bulabilirsiniz", "bul"),
        ("edebilmek", "et"),
        ("okuyabilir", "oku"),
        ("olmayabilir", "ol"),
        ("yapamayabilir", "yap"),
        ("gelmeyebilir", "gel"),
        ("kabile", "kabile"),
        ("rehabilite", "rehabilite"),
    ]);
}

#[test]
fn possessive_n_case_unit() {
    check(&[
        ("sorununun", "sorun"),
        ("oranında", "oran"),
        ("karnını", "karın"),
        ("alanında", "alan"),
        ("komutanına", "komutan"),
        ("iznini", "izin"),
        ("eşliğinde", "eşlik"),
        ("şansını", "şans"),
        ("töreninde", "tören"),
        // a plain case ending that fits the root wins over the unit
        ("kabine", "kabine"),
        ("makinesinde", "makine"),
        ("oyunda", "oyun"),
        ("metinde", "metin"),
        ("zeminde", "zemin"),
        ("yayını", "yayın"),
    ]);
}

#[test]
fn kendi_keeps_its_pronominal_n() {
    check(&[
        ("kendimizi", "kendi"),
        ("kendilerinde", "kendi"),
        ("kendinin", "kendi"),
        ("kendisine", "kendi"),
    ]);
    let rules = Stemmer::new(oz_core::StemmerConfig {
        dict_validation: false,
        ..Default::default()
    });
    assert_eq!(rules.stem("kendini"), "kendi", "also without the root list");
    let a = Stemmer::default().analyze("kendisine");
    assert_eq!(a.suffixes.len(), 1);
    assert_eq!(a.suffixes[0].label, "Irregular");
    assert_eq!(a.suffixes[0].surface, "sine");
}

#[test]
fn converb_ip() {
    check(&[
        ("okuyup", "oku"),
        ("inip", "in"),
        ("öğrenip", "öğren"),
        ("ölüp", "öl"),
        ("çağırıp", "çağır"),
        ("soyunup", "soyun"),
        ("tasvip", "tasvip"),
        ("küp", "küp"),
    ]);
}

#[test]
fn future_and_participle_acak_before_a_vowel() {
    check(&[
        ("edeceğini", "et"),
        ("öleceğimi", "öl"),
        ("verileceğini", "ver"),
        ("tanıyacağız", "tanı"),
        ("bırakacağım", "bırak"),
        ("etmeyeceğini", "et"),
        // nouns, some made from this participle, are in the root list
        ("bacağı", "bacak"),
        ("içeceği", "içecek"),
        ("tutacağı", "tutacak"),
        ("giyeceği", "giyecek"),
    ]);
}

#[test]
fn relative_ki_after_a_case_or_a_time_word() {
    check(&[
        ("yanımdaki", "yan"),
        ("karşısındaki", "karşı"),
        ("arkasındaki", "arka"),
        ("alandaki", "alan"),
        ("çevremizdeki", "çevre"),
        ("ellerindeki", "el"),
        // ki that is not the suffix
        ("mesleki", "mesleki"),
        ("etki", "etki"),
        ("türkü", "türkü"),
    ]);
}

#[test]
fn loanwords_with_front_harmony() {
    check(&[
        ("dikkate", "dikkat"),
        ("ihtimalle", "ihtimal"),
        ("golle", "gol"),
        ("vokali", "vokal"),
        ("saatin", "saat"),
        ("moralini", "moral"),
        ("kontrolümüz", "kontrol"),
        // normal back harmony
        ("salonu", "salon"),
        ("kalıba", "kalıp"),
    ]);
}

#[test]
fn copula_past_ydi_after_a_vowel() {
    check(&[
        ("gibiydi", "gibi"),
        ("kişiydi", "kişi"),
        ("adıydı", "ad"),
        ("çekiciydi", "çekici"),
        ("yazılıydı", "yazılı"),
        ("oydu", "o"),
        ("neydi", "ne"),
        ("gelmeliydi", "gel"),
        // the y belongs to the root: saray+dı, not sara+ydı
        ("saraydı", "saray"),
        ("günaydın", "günaydın"),
        ("uyduruk", "uyduruk"),
    ]);
}

#[test]
fn participle_dik_before_a_consonant() {
    check(&[
        ("yaptıklarını", "yap"),
        ("verdikten", "ver"),
        ("olduklarına", "ol"),
        ("ettiklerini", "et"),
        ("yedikleri", "ye"),
        ("sevdiklerine", "sev"),
        ("fındık", "fındık"),
        ("matematik", "matematik"),
        ("lastik", "lastik"),
    ]);
}

#[test]
fn participle_an() {
    check(&[
        ("yöneten", "yönet"),
        ("sayan", "say"),
        ("çizen", "çiz"),
        ("şişen", "şiş"),
        ("uzayan", "uza"),
        ("olandır", "ol"),
        ("soğan", "soğan"),
        ("hayvan", "hayvan"),
        ("nisan", "nisan"),
    ]);
}

#[test]
fn equative_ca() {
    check(&[
        ("kolayca", "kolay"),
        ("sakince", "sakin"),
        ("dostça", "dost"),
        ("gizlice", "gizli"),
        ("hızlıca", "hızlı"),
        // listed words keep it
        ("kabaca", "kabaca"),
        ("türkçe", "türkçe"),
        ("bahçe", "bahçe"),
        ("kaplıca", "kaplıca"),
    ]);
}

#[test]
fn plural_possessives_imiz_iniz() {
    // On `main` before the other additions; kept here as a guard.
    check(&[
        ("içinizde", "iç"),
        ("elimize", "el"),
        ("elimizde", "el"),
        ("karşınızda", "karşı"),
        ("şeyimiz", "şey"),
        ("sesiniz", "ses"),
        ("omuz", "omuz"),
        ("kımız", "kımız"),
    ]);
}

#[test]
fn demek_and_yemek_with_i() {
    check(&[
        ("diyoruz", "de"),
        ("diyorsun", "de"),
        ("diyenler", "de"),
        ("diyecek", "de"),
        ("yiyorlardı", "ye"),
        ("yiyince", "ye"),
        // not forms of demek or yemek
        ("diyetisyen", "diyetisyen"),
        ("yiyeceği", "yiyecek"),
    ]);
}

#[test]
fn copula_ken() {
    check(&[
        ("çocukken", "çocuk"),
        ("yokken", "yok"),
        ("çarşıdayken", "çarşı"),
        ("yaştayken", "yaş"),
        ("yaparlarken", "yap"),
        ("gelmişken", "gel"),
        ("geliyorken", "gel"),
        ("etken", "etken"),
        ("manken", "manken"),
    ]);
}

#[test]
fn copula_conditional_ysa_after_a_vowel() {
    check(&[
        ("tekneyse", "tekne"),
        ("oynadıysa", "oyna"),
        ("olduysa", "ol"),
        ("yaptıysan", "yap"),
        ("evdeyse", "ev"),
        ("hastaysa", "hasta"),
        // the y belongs to the root
        ("şeyse", "şey"),
        ("saraysa", "saray"),
    ]);
}

#[test]
fn o_bu_su_with_pronominal_n() {
    check(&[
        ("bunlara", "bu"),
        ("bunlarda", "bu"),
        ("şunu", "şu"),
        ("onlardaki", "o"),
    ]);
    let rules = Stemmer::new(oz_core::StemmerConfig {
        aggressive: true,
        dict_validation: false,
        ..Default::default()
    });
    assert_eq!(rules.stem("bunlara"), "bu", "in every mode");
}

#[test]
fn inability_ama() {
    check(&[
        ("edemediler", "et"),
        ("bulamıyor", "bul"),
        ("edemiyor", "et"),
        ("yapamıyordum", "yap"),
        ("gelemiyor", "gel"),
        ("ulaşamamaları", "ulaş"),
        ("kademe", "kademe"),
        ("malzeme", "malzeme"),
        // -(y)AmA never ends a word: these are a noun with a suffix, or a verbal noun
        ("odama", "oda"),
        ("masama", "masa"),
        ("kanama", "kana"),
    ]);
}

#[test]
fn negative_progressive_miyor() {
    check(&[
        ("istemiyoruz", "iste"),
        ("yapmıyor", "yap"),
        ("özlemiyorum", "özle"),
        ("bilmiyoruz", "bil"),
        ("anlamıyoruz", "anla"),
        // verbs that end in m with the plain progressive
        ("gömüyor", "göm"),
        ("emiyor", "em"),
    ]);
}

#[test]
fn question_particle_mi() {
    check(&[
        ("mıyız", "mi"),
        ("müydü", "mi"),
        ("mudur", "mi"),
        ("mide", "mide"),
    ]);
}

#[test]
fn optative_alim() {
    check(&[
        ("susalım", "sus"),
        ("keselim", "kes"),
        ("gelelim", "gel"),
        ("dönelim", "dön"),
        ("içelim", "iç"),
        ("yalım", "yalım"),
        ("çalım", "çalım"),
    ]);
}

#[test]
fn copula_evidential_ymis_after_a_vowel() {
    check(&[
        ("rüyaymış", "rüya"),
        ("liraymış", "lira"),
        ("manzaraymış", "manzara"),
        ("yaşındaymış", "yaş"),
        ("şuymuş", "şu"),
        // the y belongs to the root
        ("saraymış", "saray"),
    ]);
}

#[test]
fn ben_and_sen() {
    // bana and sana, the forms with a changed vowel, are in the held-out set, so they are not
    // used here.
    check(&[("sende", "sen"), ("sence", "sen")]);
}

#[test]
fn agent_noun_ci_stays_on_the_noun() {
    check(&[
        ("futbolcunun", "futbolcu"),
        ("devrimci", "devrimci"),
        ("gerçekçi", "gerçekçi"),
        ("denizcilik", "denizcilik"),
        // a root that ends in ç, with a vowel after it: not -CI
        ("genci", "genç"),
        ("ağacı", "ağaç"),
        ("ilacı", "ilaç"),
        ("amacı", "amaç"),
    ]);
    let aggressive = Stemmer::new(oz_core::StemmerConfig {
        aggressive: true,
        ..Default::default()
    });
    assert_eq!(aggressive.stem("futbolcunun"), "futbolcu", "in both modes");
}

#[test]
fn passive_n_after_a_vowel() {
    check(&[
        ("adanmış", "ada"),
        ("okunacak", "oku"),
        ("incelendi", "incele"),
        ("atanmış", "ata"),
        ("sınanacak", "sına"),
        // dene+r and dene+yor, not de+n+er; sol+un+un; kazan is a verb of its own
        ("dener", "dene"),
        ("deniyorum", "dene"),
        ("solunun", "sol"),
        ("kazanacak", "kazan"),
        // the plural after the participle -(y)An, not the person ending: at+an+lar
        ("atanlar", "at"),
    ]);
}

#[test]
fn birbiri_keeps_its_pronominal_n() {
    check(&[
        ("birbirinizi", "birbiri"),
        ("birbirimizden", "birbiri"),
        ("birbiriyle", "birbiri"),
    ]);
}

#[test]
fn look_alike_nouns_give_way_to_the_shorter_noun() {
    check(&[
        ("peşindeydi", "peş"),
        ("üstündeki", "üst"),
        ("belindeki", "bel"),
        ("altında", "alt"),
        ("evin", "ev"),
        ("taşın", "taş"),
        ("yerin", "yer"),
        ("yükün", "yük"),
        // on their own, or with a suffix that only they can take, they stay whole
        ("için", "için"),
        ("altın", "altın"),
        ("altınlar", "altın"),
        ("altıncı", "altıncı"),
    ]);
}
