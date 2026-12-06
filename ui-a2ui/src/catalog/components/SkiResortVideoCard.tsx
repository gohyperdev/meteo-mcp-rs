import { useEffect, useState } from 'react';
import { createComponentImplementation } from '@a2ui/react';
import { SkiResortVideoCardApi } from '../schemas';
import { strings } from '../i18n';

const YT_ID_RE = /^[A-Za-z0-9_-]{11}$/;

export const SkiResortVideoCardImpl = createComponentImplementation(
  SkiResortVideoCardApi,
  ({ props }) => {
    const rawId = typeof props.videoId === 'string' ? props.videoId.trim() : '';
    const validId = YT_ID_RE.test(rawId) ? rawId : null;
    const [playing, setPlaying] = useState(false);

    useEffect(() => {
      setPlaying(false);
    }, [validId]);

    if (!validId) {
      return null;
    }

    const t = strings(props.language);
    const watchUrl = `https://www.youtube.com/watch?v=${validId}`;
    const embedUrl = `https://www.youtube-nocookie.com/embed/${validId}?autoplay=1&rel=0`;
    const posterUrl = `https://i.ytimg.com/vi/${validId}/hqdefault.jpg`;
    const videoTitle =
      props.title || t.videoTitleFallback(props.resortName || t.videoResortFallback);

    const handleOpenExternal = () => {
      window.dispatchEvent(new CustomEvent('meteo:open-link', { detail: watchUrl }));
    };

    return (
      <article className="meteo-card video-card">
        <header className="card-header">
          <div>
            <span className="section-label">{props.badgeLabel || t.videoBadgeFallback}</span>
            <h3 className="card-title">{videoTitle}</h3>
            {props.resortName ? (
              <p className="card-subtitle">{props.resortName}</p>
            ) : null}
          </div>
          <button type="button" className="ui-btn" onClick={handleOpenExternal}>
            {t.openInYoutube}
          </button>
        </header>

        <div className="video-frame-wrap">
          {playing ? (
            <iframe
              className="video-iframe"
              src={embedUrl}
              title={videoTitle}
              referrerPolicy="strict-origin-when-cross-origin"
              allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; fullscreen"
              allowFullScreen
            />
          ) : (
            <button
              type="button"
              className="video-facade"
              onClick={() => setPlaying(true)}
              aria-label={t.playVideoAria(videoTitle)}
            >
              <img className="video-poster" src={posterUrl} alt="" loading="lazy" />
              <span className="video-facade-overlay">
                <span className="video-play-pill" aria-hidden="true">
                  {t.playSlopeVideo}
                </span>
                <span className="video-privacy-note">{t.videoPrivacyNote}</span>
              </span>
            </button>
          )}
        </div>
      </article>
    );
  },
);
