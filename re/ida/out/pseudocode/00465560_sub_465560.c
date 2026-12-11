int __usercall sub_465560@<eax>(int a1@<eax>)
{
  int v1; // eax
  const char *v2; // eax
  _DWORD *v3; // eax
  char *v4; // esi
  char *v5; // edi
  char v6; // al
  char v7; // al
  const char *v8; // eax
  const char *v10; // [esp-4h] [ebp-45Eh]
  const char *v11; // [esp-4h] [ebp-45Eh]
  _BYTE v12[260]; // [esp+150h] [ebp-30Ah] BYREF
  _BYTE v13[256]; // [esp+254h] [ebp-206h] BYREF
  _BYTE v14[172]; // [esp+354h] [ebp-106h] BYREF
  _BYTE v15[32]; // [esp+46Ch] [ebp+12h] BYREF
  _DWORD v16[3]; // [esp+48Ch] [ebp+32h]
  _DWORD v17[3]; // [esp+498h] [ebp+3Eh] BYREF
  _DWORD v18[3]; // [esp+4A4h] [ebp+4Ah] BYREF
  _BYTE v19[8]; // [esp+4B0h] [ebp+56h] BYREF
  int v20; // [esp+4B8h] [ebp+5Eh]
  int v21; // [esp+4BCh] [ebp+62h]
  int v22; // [esp+4C0h] [ebp+66h]
  int v23; // [esp+4C4h] [ebp+6Ah]
  int v24; // [esp+4C8h] [ebp+6Eh] BYREF
  int v25; // [esp+4CCh] [ebp+72h]
  int v26; // [esp+4D0h] [ebp+76h]
  int i; // [esp+4D4h] [ebp+7Ah]

  v20 = a1;
  v16[0] = off_5B2948[0];
  v16[1] = off_5B294C[0];
  v16[2] = off_5B2950;
  dword_7419EC = 1;
  if ( dword_676170 != 0 )
  {
    sub_451120(dword_676170, 0);
    v26 = sub_451150();
    sub_453090();
    sub_526480();
  }
  v25 = -1;
  v26 = sub_451090(v14, &dword_5B06B0);
  if ( v26 != 0 )
  {
    v22 = sub_452C20();
    if ( (unsigned int)v22 <= 2 )
      v25 = v22;
  }
  *(_BYTE *)(dword_5B27CC + 8) |= 0x80u;
  v21 = sub_47EE80();
  if ( v25 == -1 )
    sprintf_(*(_DWORD *)(v21 + 88), aBack);
  else
    sprintf_(*(_DWORD *)(v21 + 88), aTbg2);
  sub_4AB490();
  if ( v25 == -1 )
  {
    if ( dword_676170 != 0 )
    {
      if ( dword_676188 <= v25 )
      {
        v24 = 1;
        goto LABEL_32;
      }
      if ( dword_676188 >= 3 )
      {
        v24 = 1;
        goto LABEL_32;
      }
      v24 = dword_7C4CE0;
      sprintf_(dword_5B27CC + 100, "%d%s.qfs", dword_7C4CE0, (const char *)v16[dword_676188]);
      if ( v24 == 10 )
        v24 = 0;
      sprintf_(dword_5B27CC + 92, "%d%c", v24, *(unsigned __int8 *)v16[dword_676188]);
      *(_BYTE *)(dword_5B27CC + 8) &= ~0x80u;
    }
  }
  else
  {
    sprintf_(dword_5B27CC + 100, "11%s.qfs", (const char *)v16[v25]);
    sprintf_(dword_5B27CC + 92, "%s", (const char *)v16[v25]);
    *(_BYTE *)(dword_5B27CC + 8) &= ~0x80u;
  }
  v24 = 1;
LABEL_32:
  while ( v24 < 12 )
  {
    v22 = sub_452C20();
    v26 = sub_4510C0(v17, &v24);
    if ( v24 >= 11 )
    {
      sprintf_(v19, "BT%02d", v24 - 1);
      v21 = sub_47EE80();
      *(_DWORD *)(v21 + 92) = sub_530080();
      *(_BYTE *)(v21 + 8) |= 0x80u;
      if ( v26 != 0 )
        *(_BYTE *)(v21 + 8) &= ~0x80u;
    }
    else
    {
      sprintf_(v19, "tier%d", v24);
      v21 = sub_47EE80();
      *(_DWORD *)(v21 + 88) = sub_530080();
      *(_BYTE *)(v21 + 8) |= 0x80u;
      if ( v26 != 0 )
        *(_BYTE *)(v21 + 8) &= ~0x80u;
    }
    if ( v22 > 2 )
      v22 = -1;
    *(_BYTE *)(dword_5B27B0[7 * v24 + 7] + 118) = -1;
    if ( v22 > -1 )
    {
      v1 = 7 * (v24 + 1);
      if ( v22 <= 2 )
        *(_BYTE *)(dword_5B27B0[v1] + 118) = v22;
      else
        *(_BYTE *)(dword_5B27B0[v1] + 118) = 3;
    }
    if ( v24 < 11 )
    {
      sprintf_(v19, "st%02d", v24);
      v21 = sub_47EE80();
      *(_BYTE *)(v21 + 8) |= 0x80u;
      if ( (unsigned int)v22 <= 2 )
      {
        *(_BYTE *)(v21 + 8) &= ~0x80u;
        sprintf_(v19, "%02d%s", v24, (const char *)v16[v22]);
        sprintf_(*(_DWORD *)(v21 + 88), v19);
        v23 = dword_729290;
        v2 = (const char *)sub_4FC9D0(*(_DWORD *)(v21 + 92));
        sprintf_(v12, "%s%s", v2, v10);
        dword_729290 = sub_4922C0();
        *(_WORD *)(v21 + 96) = sub_534620();
        dword_729290 = v23;
      }
    }
    ++v24;
  }
  v3 = (_DWORD *)dword_5B27B0[0];
  *(_DWORD *)(dword_5B27B0[0] + 60) = sub_465D30;
  v3[21] = sub_465B90;
  v3[17] = sub_465C80;
  v3[18] = sub_465CB0;
  v3[19] = sub_465CF0;
  sub_465D30();
  v21 = sub_47EE80();
  if ( v21 != 0 )
  {
    *(_BYTE *)(v21 + 8) |= 0x81u;
    *(_DWORD *)(v21 + 132) = sub_465500;
  }
  v18[0] = unk_5B2958;
  v18[1] = unk_5B295C;
  LOBYTE(v18[2]) = unk_5B2960;
  v4 = (char *)v18;
  v5 = v15;
  do
  {
    v6 = *v4;
    *v5 = *v4;
    if ( v6 == 0 )
      break;
    v7 = v4[1];
    v4 += 2;
    v5[1] = v7;
    v5 += 2;
  }
  while ( v7 != 0 );
  for ( i = 0; v15[i] != 0; ++i )
    v15[i] -= 120;
  v8 = (const char *)sub_4FC9D0(v15);
  sprintf_(v13, "%s%s.txt", v8, v11);
  if ( sub_547DE0() != 0 )
    dword_7C4808 = 1;
  return 0;
}
