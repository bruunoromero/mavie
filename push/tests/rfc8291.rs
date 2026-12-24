//! The published example of RFC 8291, section 5 and appendix A.

use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD};
use mavie_push::{OneTime, Subscription};

#[test]
fn encrypts_the_published_example_exactly() {
    let subscription: Subscription = serde_json::from_str(
        r#"{
            "endpoint": "https://push.example.net/push/JzLQ3raZJfFBR0aqvOMsLrt54w4rJUsV",
            "expirationTime": null,
            "keys": {
                "p256dh": "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4",
                "auth": "BTBZMqHH6r4Tts7J_aSIgg"
            }
        }"#,
    )
    .unwrap();
    let one_time = OneTime {
        private_key: bytes("yfWPiYE-n46HLnH0KqZOF1fJJU3MYrct3AELtAQ-oRw"),
        salt: bytes("DGv6ra1nlYgDCS1FRnbzlw"),
    };

    let body = subscription
        .encrypt(b"When I grow up, I want to be a watermelon", &one_time)
        .unwrap();

    assert_eq!(
        BASE64_URL_SAFE_NO_PAD.encode(body),
        "DGv6ra1nlYgDCS1FRnbzlwAAEABBBP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27ml\
         mlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A_yl95bQpu6cVPT\
         pK4Mqgkf1CXztLVBSt2Ks3oZwbuwXPXLWyouBWLVWGNWQexSgSxsj_Qulcy4a-fN"
    );
}

fn bytes<const N: usize>(base64: &str) -> [u8; N] {
    let bytes = BASE64_URL_SAFE_NO_PAD.decode(base64).unwrap();
    bytes.try_into().unwrap()
}
