float *__usercall sub_41B8B0@<eax>(int a1@<eax>, int a2@<esi>)
{
  float *v2; // ecx
  int v3; // ecx
  int v4; // eax
  float v6; // [esp+4h] [ebp-18h]
  float v7; // [esp+8h] [ebp-14h]
  float v8[3]; // [esp+Ch] [ebp-10h] BYREF
  float *v9; // [esp+18h] [ebp-4h]

  v9 = (float *)a1;
  if ( (*(_BYTE *)(a1 + 1449) & 0x40) != 0 )
  {
    sub_41B0A0((int)v9, v8);
    goto LABEL_33;
  }
  if ( (*((_BYTE *)v9 + 1449) & 4) != 0 )
  {
    sub_41B110((int)v9, v8);
    goto LABEL_33;
  }
  if ( (*((_BYTE *)v9 + 1449) & 0x10) != 0 )
  {
LABEL_6:
    sub_41B1D0((int)v9, v8);
    goto LABEL_33;
  }
  if ( (*((_BYTE *)v9 + 1449) & 8) != 0 )
  {
    sub_41B250((int)v9, v8);
    goto LABEL_33;
  }
  if ( *((char *)v9 + 1449) < 0 )
  {
    sub_41B400((int)v9, a2, v8);
    goto LABEL_33;
  }
  if ( *((_DWORD *)v9 + 379) != 0 && *((_DWORD *)v9 + 379) != *((_DWORD *)v9 + 62) && v9[521] < dbl_591F50 )
  {
    sub_41B7E0((int)v9, v8);
    goto LABEL_33;
  }
  if ( sub_41DF60(a2) == 0 )
  {
    v9[526] = 0.0;
    if ( v9[521] <= dbl_591F50 )
    {
      if ( *((int *)v9 + 377) > 8 )
      {
        sub_448FC0(v3, 6);
        v9[377] = 0.0;
        goto LABEL_33;
      }
      if ( *((int *)v9 + 377) > 4 )
      {
        v4 = dword_64F1A4 + 84 * *((_DWORD *)v9 + 62);
        if ( 6 - *(_DWORD *)(v4 + 68) > *((_DWORD *)v9 + 369) || *(_DWORD *)(v4 + 72) + 7 < *((_DWORD *)v9 + 369) )
          goto LABEL_6;
      }
    }
    else
    {
      v9[377] = 0.0;
    }
    sub_41B6D0(v9);
    goto LABEL_33;
  }
  if ( fabs(v9[271]) < dbl_591F58 )
    ++*((_DWORD *)v9 + 526);
  if ( ((_BYTE)v9[526] & 0x20) != 0 )
    sub_41B1D0((int)v9, v8);
  else
    sub_41B6D0(v9);
  if ( *((int *)v9 + 526) > 1000 )
  {
    v9[526] = 0.0;
    if ( ((_BYTE)v9[362] & 1) == 0 )
      sub_448FC0(v2, 6);
  }
LABEL_33:
  v6 = v8[1];
  v7 = v8[2];
  *v2 = v8[0];
  v2[1] = v6;
  v2[2] = v7;
  return v2;
}
