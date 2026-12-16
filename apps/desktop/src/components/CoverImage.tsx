import { useState } from 'react';
import { resolveOfferCoverUrl } from '../lib/format';
import type { Offer } from '../types/vault';
import { Icon } from './Icon';

interface CoverImageProps {
  offer: Pick<Offer, 'title' | 'image_url' | 'steam_app_id'>;
}

export function CoverImage({ offer }: CoverImageProps) {
  const [failedUrl, setFailedUrl] = useState<string | null>(null);
  const src = resolveOfferCoverUrl(offer);
  const showFallback = src === null || failedUrl === src;

  return (
    <div className="cover-frame">
      {showFallback ? (
        <div className="cover-fallback" data-testid="cover-fallback">
          <Icon name="package" size={24} />
          <span>{offer.steam_app_id !== null ? `Steam AppID ${offer.steam_app_id}` : offer.title}</span>
        </div>
      ) : (
        <img
          src={src}
          alt={offer.title}
          width={460}
          height={215}
          className="cover-image"
          onError={() => { setFailedUrl(src); }}
        />
      )}
    </div>
  );
}
