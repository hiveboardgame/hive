use http::Method;
use serde::{de::DeserializeOwned, Serialize};
use server_fn::{
    client::Client,
    codec::MsgPack,
    error::FromServerFnError,
    server::Server,
    Http,
    Protocol,
};
#[cfg(feature = "ssr")]
use server_fn::{codec::Cbor, request::Req, ContentType};
use std::future::Future;

type MsgPackHttp = Http<MsgPack, MsgPack>;

/// Uses the browser's existing MessagePack codec for binary server functions.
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
                    .eq_ignore_ascii_case(MsgPack::CONTENT_TYPE)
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
    use server_fn::{
        codec::{CborEncoding, MsgPackEncoding},
        Decodes,
        Encodes,
        ServerFn,
    };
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
                MsgPack::CONTENT_TYPE,
                MsgPackEncoding::encode(&args).unwrap(),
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
            let decoded: GamesQueryOptions = if content_type == MsgPack::CONTENT_TYPE {
                MsgPackEncoding::decode(body).unwrap()
            } else {
                CborEncoding::decode(body).unwrap()
            };
            assert_eq!(decoded, expected);
        }
    }
}
