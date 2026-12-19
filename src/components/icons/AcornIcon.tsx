import React from 'react';

interface AcornIconProps {
  className?: string;
}

/**
 * Logo 3: Tilted faceted geometric acorn (stem + 3-facet primary cap + 2-facet white/silver nut).
 */
export const AcornIcon: React.FC<AcornIconProps> = ({ className = 'w-5 h-5' }) => (
  <svg
    viewBox="0 0 64 64"
    fill="none"
    xmlns="http://www.w3.org/2000/svg"
    className={className}
    aria-hidden="true"
  >
    {/* Curved white stem */}
    <path
      d="M39.5 19.5L41.8 14.2L44.8 15.1L42.2 20.8Z"
      fill="#FFFFFF"
    />

    {/* 3-facet cap in active primary color */}
    <polygon
      points="24,20 35,16 42,19 37,24 27,24"
      fill="var(--scrat-primary)"
    />
    <polygon
      points="24,20 35,16 37,24 27,24"
      fill="#FFFFFF"
      opacity="0.22"
    />
    <polygon
      points="19,26 24,20 27,24 37,24 42,19 47,26 44,31 20,28"
      fill="var(--scrat-primary)"
    />
    <polygon
      points="37,24 42,19 47,26 44,31 33,29"
      fill="#000000"
      opacity="0.20"
    />

    {/* 2-facet white / cool-gray nut body */}
    <polygon
      points="21,29 33,31 26,48 18,41"
      fill="#FFFFFF"
    />
    <polygon
      points="33,31 44,32 39,46 26,48"
      fill="#D4D4D8"
    />
  </svg>
);

interface ScratLogoBadgeProps {
  size?: 'sm' | 'md' | 'lg';
  className?: string;
}

export const ScratLogoBadge: React.FC<ScratLogoBadgeProps> = ({
  size = 'md',
  className = '',
}) => {
  const dims =
    size === 'sm'
      ? 'w-6 h-6 rounded-lg'
      : size === 'lg'
        ? 'w-11 h-11 rounded-2xl'
        : 'w-7 h-7 rounded-lg';
  const iconSize =
    size === 'sm' ? 'w-4 h-4' : size === 'lg' ? 'w-7 h-7' : 'w-5 h-5';

  return (
    <div
      className={`${dims} flex items-center justify-center shrink-0 border ${className}`}
      style={{
        backgroundColor: '#1B1E20',
        borderColor: 'rgba(255, 255, 255, 0.14)',
      }}
    >
      <AcornIcon className={iconSize} />
    </div>
  );
};
