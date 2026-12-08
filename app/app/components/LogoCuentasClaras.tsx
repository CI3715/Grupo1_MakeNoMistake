import React from 'react';

interface Props {
  /** «claro»: texto blanco (sobre fondos morados/oscuros). «oscuro»: texto oscuro (sobre fondos claros). */
  tono?: 'claro' | 'oscuro';
  /** Muestra «TU DINERO, EN ORDEN» debajo del nombre. */
  mostrarLema?: boolean;
  /** Oculta el nombre en escritorio (barra lateral minimizada); en teléfono siempre se ve. */
  soloIcono?: boolean;
  className?: string;
}

/**
 * Logo de Cuentas Claras: ícono de la aplicación + nombre. Mismo layout del Figma
 * (fila, centrado, gap 10px, alto 36px). Se usa en la barra lateral y en la bienvenida.
 */
export const LogoCuentasClaras: React.FC<Props> = ({
  tono = 'claro',
  mostrarLema = true,
  soloIcono = false,
  className = '',
}) => {
  const colorNombre = tono === 'claro' ? 'text-white' : 'text-[#211337]';
  const colorLema = tono === 'claro' ? 'text-purple-300/70' : 'text-gray-500';

  return (
    <div className={`flex flex-row items-center gap-[10px] h-9 ${className}`} role="img" aria-label="Cuentas claras">
      {/* Mismo ícono de la aplicación (src-tauri/icons/icon.png). Es estático: no pasa por next/image. */}
      {/* eslint-disable-next-line @next/next/no-img-element */}
      <img
        src="/logo-cuentas-claras.png"
        width={36}
        height={36}
        alt=""
        aria-hidden="true"
        draggable={false}
        className="shrink-0 rounded-[9px]"
      />
      <div className={`flex-col justify-center leading-none ${soloIcono ? 'flex md:hidden' : 'flex'}`}>
        <span className={`text-[15px] font-semibold tracking-tight lowercase ${colorNombre}`}>
          cuentas claras
        </span>
        {mostrarLema && (
          <span className={`mt-1 text-[8px] font-medium tracking-[0.14em] uppercase ${colorLema}`}>
            Tu dinero, en orden
          </span>
        )}
      </div>
    </div>
  );
};
