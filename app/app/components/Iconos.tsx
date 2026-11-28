'use client';

import React from 'react';

export interface IconoProps {
  className?: string;
  size?: number;
  width?: number | string;
  height?: number | string;
  strokeWidth?: number;
  'aria-hidden'?: boolean | 'true' | 'false';
}

/**
 * Catálogo de iconos SVG minimalistas, estilizados y vectoriales para Cuentas Claras.
 * Diseñados con trazos limpios de 24x24 que heredan color (`currentColor`)
 * y se adaptan automáticamente a modo claro y oscuro con Tailwind CSS.
 */

export const IconoCalendario: React.FC<IconoProps> = ({
  className = 'w-5 h-5',
  size,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <rect x="3" y="4" width="18" height="18" rx="2" ry="2" />
    <line x1="16" y1="2" x2="16" y2="6" />
    <line x1="8" y1="2" x2="8" y2="6" />
    <line x1="3" y1="10" x2="21" y2="10" />
  </svg>
);

export const IconoBilletera: React.FC<IconoProps> = ({
  className = 'w-5 h-5',
  size,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <rect x="2" y="5" width="20" height="14" rx="3" />
    <path d="M2 10h20" />
    <path d="M16 14h2" />
  </svg>
);

export const IconoDetalleCuenta: React.FC<IconoProps> = ({
  className = 'w-5 h-5',
  size,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <line x1="18" y1="20" x2="18" y2="10" />
    <line x1="12" y1="20" x2="12" y2="4" />
    <line x1="6" y1="20" x2="6" y2="14" />
  </svg>
);

export const IconoTasasCambio: React.FC<IconoProps> = ({
  className = 'w-5 h-5',
  size,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <path d="M21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16z" />
    <path d="m7.5 12 3 3 6-6" />
  </svg>
);

export const IconoIntercambio: React.FC<IconoProps> = ({
  className = 'w-5 h-5',
  size,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <path d="m16 3 4 4-4 4" />
    <path d="M20 7H4" />
    <path d="m8 21-4-4 4-4" />
    <path d="M4 17h16" />
  </svg>
);

export const IconoPatrimonio: React.FC<IconoProps> = ({
  className = 'w-5 h-5',
  size,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <path d="M3 21h18" />
    <path d="M5 21V10" />
    <path d="M19 21V10" />
    <path d="M9 21V10" />
    <path d="M15 21V10" />
    <path d="m2 10 10-6 10 6" />
  </svg>
);

export const IconoAmigos: React.FC<IconoProps> = ({
  className = 'w-5 h-5',
  size,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <circle cx="9" cy="7" r="4" />
    <path d="M3 21v-2a4 4 0 0 1 4-4h4a4 4 0 0 1 4 4v2" />
    <path d="M16 3.13a4 4 0 0 1 0 7.75" />
    <path d="M21 21v-2a4 4 0 0 0-3-3.85" />
  </svg>
);

export const IconoGrupos: React.FC<IconoProps> = ({
  className = 'w-5 h-5',
  size,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <path d="M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2" />
    <circle cx="9" cy="7" r="4" />
    <path d="M23 21v-2a4 4 0 0 0-3-3.87" />
    <path d="M16 3.13a4 4 0 0 1 0 7.75" />
  </svg>
);

export const IconoUsuario: React.FC<IconoProps> = ({
  className = 'w-5 h-5',
  size,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <circle cx="12" cy="7" r="4" />
    <path d="M6 21v-2a6 6 0 0 1 12 0v2" />
  </svg>
);

export const IconoSol: React.FC<IconoProps> = ({
  className = 'w-4 h-4',
  size,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <circle cx="12" cy="12" r="4" />
    <path d="M12 2v2" />
    <path d="M12 20v2" />
    <path d="m4.93 4.93 1.41 1.41" />
    <path d="m17.66 17.66 1.41 1.41" />
    <path d="M2 12h2" />
    <path d="M20 12h2" />
    <path d="m6.34 17.66-1.41 1.41" />
    <path d="m19.07 4.93-1.41 1.41" />
  </svg>
);

export const IconoLuna: React.FC<IconoProps> = ({
  className = 'w-4 h-4',
  size,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z" />
  </svg>
);

export const IconoRecibo: React.FC<IconoProps> = ({
  className = 'w-5 h-5',
  size,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <path d="M4 2v20l2-1 2 1 2-1 2 1 2-1 2 1 2-1 2 1V2l-2 1-2-1-2 1-2-1-2 1-2-1-2 1-2-1Z" />
    <path d="M8 7h8" />
    <path d="M8 11h8" />
    <path d="M8 15h5" />
  </svg>
);

export const IconoAlerta: React.FC<IconoProps> = ({
  className = 'w-5 h-5',
  size,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z" />
    <line x1="12" y1="9" x2="12" y2="13" />
    <line x1="12" y1="17" x2="12.01" y2="17" />
  </svg>
);

export const IconoCheck: React.FC<IconoProps> = ({
  className = '',
  size,
  width,
  height,
  strokeWidth = 2,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={width ?? size ?? 16}
    height={height ?? size ?? 16}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={`size-4 shrink-0 ${className}`}
    aria-hidden={ariaHidden}
  >
    <polyline points="20 6 9 17 4 12" />
  </svg>
);

export const IconoCheckCirculo: React.FC<IconoProps> = ({
  className = '',
  size,
  width,
  height,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={width ?? size ?? 16}
    height={height ?? size ?? 16}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={`size-4 shrink-0 ${className}`}
    aria-hidden={ariaHidden}
  >
    <circle cx="12" cy="12" r="10" />
    <path d="m9 12 2 2 4-4" />
  </svg>
);

export const IconoCruz: React.FC<IconoProps> = ({
  className = 'w-4 h-4',
  size,
  strokeWidth = 2,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <line x1="18" y1="6" x2="6" y2="18" />
    <line x1="6" y1="6" x2="18" y2="18" />
  </svg>
);

export const IconoMas: React.FC<IconoProps> = ({
  className = 'w-4 h-4',
  size,
  strokeWidth = 2,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <line x1="12" y1="5" x2="12" y2="19" />
    <line x1="5" y1="12" x2="19" y2="12" />
  </svg>
);

export const IconoMenos: React.FC<IconoProps> = ({
  className = 'w-4 h-4',
  size,
  strokeWidth = 2,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <line x1="5" y1="12" x2="19" y2="12" />
  </svg>
);

export const IconoBuscar: React.FC<IconoProps> = ({
  className = 'w-4 h-4',
  size,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <circle cx="11" cy="11" r="8" />
    <path d="m21 21-4.3-4.3" />
  </svg>
);

export const IconoFlechaIzquierda: React.FC<IconoProps> = ({
  className = 'w-4 h-4',
  size,
  strokeWidth = 2,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <line x1="19" y1="12" x2="5" y2="12" />
    <polyline points="12 19 5 12 12 5" />
  </svg>
);

export const IconoFlechaDerecha: React.FC<IconoProps> = ({
  className = 'w-4 h-4',
  size,
  strokeWidth = 2,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <line x1="5" y1="12" x2="19" y2="12" />
    <polyline points="12 5 19 12 12 19" />
  </svg>
);

export const IconoPapelera: React.FC<IconoProps> = ({
  className = 'w-4 h-4',
  size,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <polyline points="3 6 5 6 21 6" />
    <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />
    <line x1="10" y1="11" x2="10" y2="17" />
    <line x1="14" y1="11" x2="14" y2="17" />
  </svg>
);

export const IconoFlechaArribaDerecha: React.FC<IconoProps> = ({
  className = 'w-4 h-4',
  size,
  strokeWidth = 2,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <line x1="7" y1="17" x2="17" y2="7" />
    <polyline points="7 7 17 7 17 17" />
  </svg>
);

export const IconoFlechaAbajoDerecha: React.FC<IconoProps> = ({
  className = 'w-4 h-4',
  size,
  strokeWidth = 2,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <line x1="7" y1="7" x2="17" y2="17" />
    <polyline points="17 7 17 17 7 17" />
  </svg>
);

export const IconoCopiaSeguridad: React.FC<IconoProps> = ({
  className = 'w-4 h-4',
  size,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <rect x="3" y="4" width="18" height="5" rx="1.5" />
    <path d="M5 9v9a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V9" />
    <path d="M12 12v5" />
    <polyline points="9.5 14.5 12 17 14.5 14.5" />
  </svg>
);

export const IconoSincronizacion: React.FC<IconoProps> = ({
  className = 'w-4 h-4',
  size,
  width,
  height,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size ?? width}
    height={size ?? height}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <path d="M20 11a8 8 0 0 0-14.3-4.5L4 8.5" />
    <polyline points="4 4 4 8.5 8.5 8.5" />
    <path d="M4 13a8 8 0 0 0 14.3 4.5L20 15.5" />
    <polyline points="20 20 20 15.5 15.5 15.5" />
  </svg>
);

export const IconoLogo: React.FC<IconoProps> = ({
  className = 'w-5 h-5',
  size,
  width = 20,
  height = 20,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size ?? width}
    height={size ?? height}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <circle cx="12" cy="12" r="9" />
    <path d="m8 12.5 2.8 2.8 5.2-5.6" />
  </svg>
);

export const IconoPaleta: React.FC<IconoProps> = ({
  className = 'w-4 h-4',
  size,
  width = 16,
  height = 16,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size ?? width}
    height={size ?? height}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <path d="M12 3a9 9 0 1 0 0 18c1 0 1.7-.8 1.7-1.7 0-.5-.2-.9-.5-1.2-.3-.3-.5-.7-.5-1.2 0-.9.7-1.6 1.6-1.6H16a5 5 0 0 0 5-5c0-4-4-7.3-9-7.3Z" />
    <path d="M7.5 11h.01M10 7.5h.01M14.5 7.5h.01" />
  </svg>
);

export const IconoEfectivo: React.FC<IconoProps> = ({
  className = 'w-5 h-5',
  size,
  width = 20,
  height = 20,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size ?? width}
    height={size ?? height}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <rect x="2.5" y="6" width="19" height="12" rx="2.5" />
    <circle cx="12" cy="12" r="2.5" />
    <path d="M6 12h.01M18 12h.01" />
  </svg>
);

export const IconoBanco: React.FC<IconoProps> = ({
  className = 'w-5 h-5',
  size,
  width = 20,
  height = 20,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size ?? width}
    height={size ?? height}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <path d="M12 3 3 8h18l-9-5Z" />
    <path d="M5 10.5v7M9.5 10.5v7M14.5 10.5v7M19 10.5v7M3 21h18" />
  </svg>
);

export const IconoTipo: React.FC<IconoProps & { tipo: string }> = ({ tipo, ...props }) => {
  switch (tipo) {
    case 'banco':
      return <IconoBanco {...props} />;
    case 'billetera_digital':
      return <IconoBilletera {...props} />;
    default:
      return <IconoEfectivo {...props} />;
  }
};

export const IconoFlechaAtras: React.FC<IconoProps> = (props) => <IconoFlechaIzquierda {...props} />;
export const IconoFlechaAdelante: React.FC<IconoProps> = (props) => <IconoFlechaDerecha {...props} />;
export const IconoIngreso: React.FC<IconoProps> = (props) => <IconoFlechaAbajoDerecha {...props} />;
export const IconoGasto: React.FC<IconoProps> = (props) => <IconoFlechaArribaDerecha {...props} />;
export const IconoX: React.FC<IconoProps> = (props) => <IconoCruz {...props} />;
export const IconoAdvertencia: React.FC<IconoProps> = (props) => <IconoAlerta {...props} />;

export const IconoTendencia: React.FC<IconoProps> = ({
  className = 'w-5 h-5',
  size,
  width = 20,
  height = 20,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size ?? width}
    height={size ?? height}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <polyline points="22 7 13.5 15.5 8.5 10.5 2 17" />
    <polyline points="16 7 22 7 22 13" />
  </svg>
);

export const IconoCorregir: React.FC<IconoProps> = ({
  className = 'w-4 h-4',
  size,
  width = 16,
  height = 16,
  strokeWidth = 1.75,
  'aria-hidden': ariaHidden = true,
}) => (
  <svg
    width={size ?? width}
    height={size ?? height}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className={className}
    aria-hidden={ariaHidden}
  >
    <path d="M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7" />
    <path d="M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 1 1-4 9.5-9.5z" />
  </svg>
);
