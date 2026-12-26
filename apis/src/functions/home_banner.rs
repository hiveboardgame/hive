use crate::{
    responses::{HomeBanner, RenderedHomeBanner},
    security::csrf::CsrfClient,
};
use leptos::prelude::*;

#[server(client = CsrfClient)]
pub async fn get() -> Result<Option<RenderedHomeBanner>, ServerFnError> {
    use crate::{common::render_banner_markdown, functions::db::pool};
    use db_lib::{get_conn, models};
    let pool = pool().await?;
    let mut conn = get_conn(&pool).await?;
    let banner = models::HomeBanner::get(&mut conn).await?;
    Ok(banner.display.then(|| RenderedHomeBanner {
        title: banner.title,
        content: banner.content.clone(),
        content_html: render_banner_markdown(&banner.content),
        starts_at: banner.starts_at,
    }))
}

#[server(client = CsrfClient)]
pub async fn get_with_display() -> Result<(HomeBanner, bool), ServerFnError> {
    use crate::functions::{auth::identity::ensure_admin, db::pool};
    use db_lib::{get_conn, models};
    let pool = pool().await?;
    let mut conn = get_conn(&pool).await?;
    ensure_admin(&mut conn).await?;
    let banner = models::HomeBanner::get(&mut conn).await?;
    let display = banner.display;
    let banner = HomeBanner::from_model_ignore_display(banner);
    Ok((banner, display))
}

#[server(client = CsrfClient)]
pub async fn update(
    title: String,
    content: String,
    display: bool,
    starts_at: String,
) -> Result<(), ServerFnError> {
    use crate::functions::{auth::identity::ensure_admin, db::pool};
    use chrono::{DateTime, Utc};
    use db_lib::{get_conn, models};
    let pool = pool().await?;
    let mut conn = get_conn(&pool).await?;
    ensure_admin(&mut conn).await?;
    let starts_at = match starts_at.trim() {
        "" => None,
        value => Some(
            DateTime::parse_from_rfc3339(value)
                .map_err(|e| ServerFnError::new(format!("invalid event time: {e}")))?
                .with_timezone(&Utc),
        ),
    };
    let mut banner = models::HomeBanner::get(&mut conn).await?;
    banner.title = title;
    banner.content = content;
    banner.display = display;
    banner.starts_at = starts_at;
    banner.update(&mut conn).await?;
    leptos_actix::redirect("/");
    Ok(())
}
