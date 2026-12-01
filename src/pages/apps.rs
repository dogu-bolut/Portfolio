use leptos::prelude::*;
use leptos_meta::{Meta, Title};

use crate::components::{
    trigger_id, Contact, Hero, ImageModal, NextUp, SectionHeading, Showcase, TechStack,
};
use crate::data::{
    app_count, APPS, APPS_BLURB, APPS_HEADING, APPS_HERO_LINKS, APPS_INTRO, APPS_SHOWCASE_TITLE,
    APPS_TECH, APP_GALLERY_LABEL, BUILT_WITH, GOOGLE_PLAY_LABEL, LEGAL_INFO, META_APPS,
    STORE_PREVIEW,
};
use crate::dom;

#[component]
pub fn AppsPage() -> impl IntoView {
    // Which app the hero listing shows, and which of its screenshots is enlarged.
    let active = RwSignal::new(0_usize);
    let open_shot = RwSignal::new(None::<usize>);
    let app = move || APPS[active.get()];

    view! {
        <Title text="Dogu Bolut — Apps"/>
        <Meta name="description" content=META_APPS/>
        <Hero intro=APPS_INTRO socials=APPS_HERO_LINKS>
            <Showcase
                title=APPS_SHOWCASE_TITLE
                caption=format!("{} on Google Play · click to enlarge", app_count(APPS.len()))
                variant="store"
            >
                {move || {
                    let app = app();
                    let total = app.screenshots.len();
                    view! {
                        <div class="store-head">
                            <img class="store-icon" src=app.icon alt=""/>
                            <div class="store-meta">
                                <strong>{app.name}</strong>
                                <span>{app.platform}</span>
                            </div>
                            <a
                                class="link-pill"
                                href=app.store_url
                                target="_blank"
                                rel="noopener noreferrer"
                            >
                                <i class="fa-brands fa-google-play" aria-hidden="true"></i>
                                {GOOGLE_PLAY_LABEL}
                            </a>
                        </div>
                        <div class="store-shots" role="group" aria-label=format!("{} screenshots", app.name)>
                            {app
                                .screenshots
                                .iter()
                                .take(STORE_PREVIEW)
                                .enumerate()
                                .map(|(i, shot)| {
                                    view! {
                                        <button
                                            id=trigger_id(i)
                                            class="store-shot"
                                            type="button"
                                            style:--i=i.to_string()
                                            aria-label=format!("Open screenshot {} of {}: {}", i + 1, total, shot.alt)
                                            on:click=move |_| open_shot.set(Some(i))
                                        >
                                            <img src=shot.src alt=""/>
                                            <span class="browser-zoom" aria-hidden="true">
                                                <i class="fa-solid fa-expand"></i>
                                            </span>
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                }}
                // Only worth showing once there is more than one app to switch between.
                {(APPS.len() > 1)
                    .then(|| {
                        view! {
                            <div class="store-tabs" role="group" aria-label=APPS_HEADING>
                                {APPS
                                    .iter()
                                    .enumerate()
                                    .map(|(i, app)| {
                                        view! {
                                            <button
                                                class="store-tab"
                                                type="button"
                                                class:active=move || active.get() == i
                                                aria-pressed=move || (active.get() == i).to_string()
                                                aria-label=format!("Show {}", app.name)
                                                on:click=move |_| {
                                                    open_shot.set(None);
                                                    active.set(i);
                                                }
                                            >
                                                <img src=app.icon alt=""/>
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        }
                    })}
            </Showcase>
        </Hero>

        <section id="apps" class="section bg-0">
            <div class="container">
                <SectionHeading text=APPS_HEADING/>
                <div class="app-list">
                    {APPS
                        .iter()
                        .map(|app| {
                            view! {
                                <article class="app-card" id=app.slug on:mousemove=dom::track_glow>
                                    <div class="app-main">
                                        <div class="app-head">
                                            <img class="app-icon" src=app.icon alt="" loading="lazy"/>
                                            <div class="app-title">
                                                <span class="tag">{app.tag}</span>
                                                <h2>
                                                    <a href=app.store_url target="_blank" rel="noopener noreferrer">
                                                        {app.name}
                                                    </a>
                                                </h2>
                                            </div>
                                        </div>
                                        <p class="app-tagline">{app.tagline}</p>
                                        <p class="app-description">{app.description}</p>
                                        <div class="pill-row">
                                            <a
                                                class="link-pill"
                                                href=app.store_url
                                                target="_blank"
                                                rel="noopener noreferrer"
                                            >
                                                {GOOGLE_PLAY_LABEL}
                                                <i class="fa fa-arrow-right" aria-hidden="true"></i>
                                            </a>
                                            {app
                                                .privacy
                                                .map(|path| {
                                                    view! {
                                                        <a class="link-pill" href=path rel="external">
                                                            {LEGAL_INFO}
                                                            <i class="fa fa-arrow-right" aria-hidden="true"></i>
                                                        </a>
                                                    }
                                                })}
                                        </div>
                                    </div>
                                    <div class="app-side">
                                        <ul class="app-highlights">
                                            {app
                                                .highlights
                                                .iter()
                                                .map(|highlight| {
                                                    view! {
                                                        <li>
                                                            <span class="app-highlight-icon" aria-hidden="true">
                                                                <i class=highlight.icon></i>
                                                            </span>
                                                            <span>{highlight.text}</span>
                                                        </li>
                                                    }
                                                })
                                                .collect_view()}
                                        </ul>
                                        <div class="app-stack">
                                            <h3>{BUILT_WITH}</h3>
                                            <ul class="chips">
                                                {app
                                                    .stack
                                                    .iter()
                                                    .map(|item| view! { <li class="chip">{*item}</li> })
                                                    .collect_view()}
                                            </ul>
                                        </div>
                                    </div>
                                </article>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </section>

        <TechStack groups=APPS_TECH/>
        <NextUp current=3/>
        <Contact blurb=APPS_BLURB/>
        // Rebuilt when another app is picked, so the gallery holds its screenshots.
        {move || {
            view! { <ImageModal images=app().screenshots index=open_shot label=APP_GALLERY_LABEL/> }
        }}
    }
}
