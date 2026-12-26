use http::Method;
use serde::{de::DeserializeOwned, Serialize};
use server_fn::{
    client::Client,
    codec::Post,
    error::FromServerFnError,
    server::Server,
    Bytes,
    ContentType,
    Decodes,
    Encodes,
    Format,
    FormatType,
    Http,
    Protocol,
};
#[cfg(feature = "ssr")]
use server_fn::{codec::Cbor, request::Req};
use std::future::Future;

pub struct NamedMsgPackEncoding;

impl ContentType for NamedMsgPackEncoding {
    const CONTENT_TYPE: &'static str = "application/msgpack";
}

impl FormatType for NamedMsgPackEncoding {
    const FORMAT_TYPE: Format = Format::Binary;
}

// Field names keep tabs from the previous release decodable when a response type gains a field.
impl<T: Serialize> Encodes<T> for NamedMsgPackEncoding {
    type Error = rmp_serde::encode::Error;

    fn encode(value: &T) -> Result<Bytes, Self::Error> {
        rmp_serde::to_vec_named(value).map(Bytes::from)
    }
}

impl<T: DeserializeOwned> Decodes<T> for NamedMsgPackEncoding {
    type Error = rmp_serde::decode::Error;

    fn decode(bytes: Bytes) -> Result<T, Self::Error> {
        rmp_serde::from_slice(&bytes)
    }
}

type NamedMsgPack = Post<NamedMsgPackEncoding>;
type MsgPackHttp = Http<NamedMsgPack, NamedMsgPack>;

pub struct BinaryRpc;

impl<Input, Output, C, S, E> Protocol<Input, Output, C, S, E> for BinaryRpc
where
    Input: DeserializeOwned + Serialize + Send,
    Output: DeserializeOwned + Serialize + Send,
    C: Client<E>,
    S: Server<E>,
    E: FromServerFnError + Send,
{
    const METHOD: Method = Method::POST;

    async fn run_server<F, Fut>(request: S::Request, handler: F) -> Result<S::Response, E>
    where
        F: Fn(Input) -> Fut + Send,
        Fut: Future<Output = Result<Output, E>> + Send,
    {
        // Tabs opened before the deployment can keep using CBOR until they reload.
        #[cfg(feature = "ssr")]
        if !request
            .to_content_type()
            .as_deref()
            .and_then(|value| value.split(';').next())
            .is_some_and(|media_type| {
                media_type
                    .trim()
                    .eq_ignore_ascii_case(NamedMsgPackEncoding::CONTENT_TYPE)
            })
        {
            return <Http<Cbor, Cbor> as Protocol<Input, Output, C, S, E>>::run_server(
                request, handler,
            )
            .await;
        }

        <MsgPackHttp as Protocol<Input, Output, C, S, E>>::run_server(request, handler).await
    }

    async fn run_client(path: &str, input: Input) -> Result<Output, E> {
        <MsgPackHttp as Protocol<Input, Output, C, S, E>>::run_client(path, input).await
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use actix_web::{http::header, test, App};
    use leptos::prelude::*;
    use server_fn::{codec::CborEncoding, ServerFn};
    use shared_types::GamesQueryOptions;

    #[server(protocol = BinaryRpc)]
    async fn echo_game_query(
        options: GamesQueryOptions,
    ) -> Result<GamesQueryOptions, ServerFnError> {
        Ok(options)
    }

    #[actix_web::test]
    async fn binary_rpc_accepts_both_wire_formats() {
        let app = test::init_service(
            App::new().route(EchoGameQuery::PATH, leptos_actix::handle_server_fns()),
        )
        .await;
        let expected = GamesQueryOptions {
            player1: Some("opponent".to_owned()),
            position_hash: Some(i64::MIN),
            ..Default::default()
        };
        let args = EchoGameQuery {
            options: expected.clone(),
        };
        let requests = [
            (Cbor::CONTENT_TYPE, CborEncoding::encode(&args).unwrap()),
            (
                NamedMsgPackEncoding::CONTENT_TYPE,
                NamedMsgPackEncoding::encode(&args).unwrap(),
            ),
        ];

        for (content_type, body) in requests {
            let request = test::TestRequest::post()
                .uri(EchoGameQuery::PATH)
                .insert_header((header::CONTENT_TYPE, content_type))
                .insert_header((header::ACCEPT, content_type))
                .set_payload(body)
                .to_request();
            let response = test::call_service(&app, request).await;
            assert!(response.status().is_success());
            assert_eq!(
                response.headers().get(header::CONTENT_TYPE).unwrap(),
                content_type
            );
            let body = test::read_body(response).await;
            let decoded: GamesQueryOptions = if content_type == NamedMsgPackEncoding::CONTENT_TYPE {
                NamedMsgPackEncoding::decode(body).unwrap()
            } else {
                CborEncoding::decode(body).unwrap()
            };
            assert_eq!(decoded, expected);
        }
    }

    #[actix_web::test]
    async fn named_fields_survive_a_new_field_in_the_response() {
        #[derive(serde::Serialize)]
        struct Next {
            id: u32,
            added: String,
            name: String,
        }
        #[derive(serde::Deserialize)]
        struct Previous {
            id: u32,
            name: String,
        }

        let bytes = NamedMsgPackEncoding::encode(&Next {
            id: 7,
            added: "new".to_owned(),
            name: "game".to_owned(),
        })
        .unwrap();
        let previous: Previous = NamedMsgPackEncoding::decode(bytes).unwrap();
        assert_eq!((previous.id, previous.name.as_str()), (7, "game"));
    }
}
