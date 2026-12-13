int __usercall sub_431550@<eax>(int a1@<eax>, int a2@<edx>)
{
  int v2; // eax
  _DWORD *v3; // edi
  _DWORD *v4; // esi
  _DWORD *v5; // edi
  _DWORD *v6; // esi
  int v7; // ecx
  float *v8; // esi
  double v9; // st7
  double v10; // st6
  _DWORD *v11; // edi
  _DWORD *v12; // esi
  int result; // eax
  float v14[23]; // [esp+4h] [ebp-7Ch] BYREF
  float v15; // [esp+60h] [ebp-20h]
  float v16; // [esp+64h] [ebp-1Ch]
  float v17; // [esp+68h] [ebp-18h]
  int v18; // [esp+6Ch] [ebp-14h]
  int v19; // [esp+70h] [ebp-10h]
  int v20; // [esp+74h] [ebp-Ch]
  int v21; // [esp+78h] [ebp-8h]
  int v22; // [esp+7Ch] [ebp-4h]

  v18 = a1;
  v19 = a2;
  v20 = 0;
  v22 = 0;
  v21 = 1063172178;
  if ( *(_WORD *)(a2 + 68) == 2 )
    v20 = 2;
  HIWORD(v2) = HIWORD(v19);
  LOWORD(v2) = *(_WORD *)(v19 + 70);
  switch ( v2 )
  {
    case 0:
      v21 = 1063172178;
      v22 = 0;
      break;
    case 1:
      v21 = 1059816735;
      v22 = 2;
      break;
    case 2:
      v21 = 1061158912;
      v22 = 1;
      break;
    case 3:
      v21 = 1061997773;
      v22 = 3;
      break;
    default:
      break;
  }
  v3 = (_DWORD *)(v18 + 8);
  v4 = (_DWORD *)v19;
  *(_DWORD *)(v18 + 8) = *(_DWORD *)v19;
  *++v3 = *++v4;
  v3[1] = v4[1];
  *(float *)(v18 + 32) = *(float *)(v19 + 12);
  qmemcpy((void *)(v18 + 52), (const void *)(v19 + 16), 0x24u);
  v5 = (_DWORD *)(v18 + 144);
  v6 = (_DWORD *)(v19 + 52);
  *(_DWORD *)(v18 + 144) = *(_DWORD *)(v19 + 52);
  *++v5 = *++v6;
  v5[1] = v6[1];
  sub_4F4A20(
    *(_DWORD *)(v18 + 32),
    *(_DWORD *)(v18 + 144),
    *(_DWORD *)(v18 + 148),
    *(_DWORD *)(v18 + 152),
    v20,
    v22,
    v21);
  *(float *)(v18 + 44) = *(float *)(v18 + 44) * flt_592844;
  sub_439350(v7, v14);
  sub_439FE0();
  v8 = (float *)(dword_64F1A4 + 84 * LODWORD(v14[0]));
  v15 = *v8++;
  v16 = *v8;
  v17 = v8[1];
  v9 = *(float *)v19 - v15;
  v10 = *(float *)(v19 + 4) - v16;
  v14[22] = *(float *)(v19 + 8) - v17;
  v14[21] = v10;
  v14[20] = v9;
  sub_4F4590(0, LODWORD(v14[0]));
  qmemcpy((void *)(v18 + 248), v14, 80);
  v11 = (_DWORD *)(v18 + 8);
  v12 = (_DWORD *)v19;
  *(_DWORD *)(v18 + 8) = *(_DWORD *)v19;
  *++v11 = *++v12;
  v11[1] = v12[1];
  qmemcpy((void *)(v18 + 52), (const void *)(v19 + 16), 0x24u);
  *(_BYTE *)(v18 + 6) = 0;
  result = v18;
  *(_BYTE *)(v18 + 4) = 0;
  return result;
}
