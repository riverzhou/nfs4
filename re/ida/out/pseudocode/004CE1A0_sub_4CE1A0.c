int __usercall sub_4CE1A0@<eax>(int result@<eax>)
{
  __int16 v1; // ax
  int v2; // ebx
  int v3; // [esp+18h] [ebp-34h]
  __int16 v4; // [esp+1Ch] [ebp-30h]
  int i; // [esp+20h] [ebp-2Ch]
  int v6; // [esp+24h] [ebp-28h]
  float v7; // [esp+28h] [ebp-24h]
  int v8; // [esp+2Ch] [ebp-20h]
  _DWORD *v9; // [esp+2Ch] [ebp-20h]
  int v10; // [esp+30h] [ebp-1Ch]
  int v11; // [esp+38h] [ebp-14h]
  float v12; // [esp+48h] [ebp-4h]

  v10 = result;
  if ( dword_7C8580 != 0 )
  {
    if ( dword_7C8580 == 1 )
      v1 = 67;
    else
      v1 = 66;
    v4 = v1;
    if ( dword_7C8590 == 0 )
      v4 = v1 | 8;
    if ( sub_442760() == 2 )
      LOBYTE(v4) = v4 | 8;
    v12 = *(float *)(v10 + 8) * flt_7C8598 + *(float *)&dword_7C85A4;
    v7 = *(float *)(v10 + 16) * flt_7C8598 + *(float *)&dword_7C85A8;
    sub_4CD850((int)byte_7C9B40, v12, v7);
    if ( dword_7C85C0 != 0 )
      sub_4CD6D0();
    result = dword_828FD8 + 10816 - dword_828FD0;
    if ( result <= dword_828FD4 )
    {
      v8 = dword_828FD8;
      v11 = 0;
      v6 = 0;
      for ( i = 0; ; i = 0 )
      {
        while ( i < 12 )
        {
          if ( (byte_7C9B40[416 * i + 52 + 32 * v6]
              & (unsigned __int8)(byte_7C9B40[416 * i + 20 + 32 * v6]
                                & byte_7C9B40[416 * i + 436 + 32 * v6]
                                & byte_7C9B40[416 * i + 468 + 32 * v6])) == 0 )
          {
            *(_WORD *)(v8 + 4) = 0;
            *(_DWORD *)v8 = v8 + 64;
            *(_WORD *)(v8 + 6) = v4;
            *(_DWORD *)(v8 + 8) = &byte_7C9B40[416 * i + 32 * v6];
            *(_DWORD *)(v8 + 12) = &byte_7C9B40[416 * i + 416 + 32 * v6];
            *(_DWORD *)(v8 + 16) = &byte_7C9B40[416 * i + 448 + 32 * v6];
            *(_DWORD *)(v8 + 20) = &byte_7C9B40[416 * i + 32 + 32 * v6];
            *(_DWORD *)(v8 + 24) = &unk_7C85AC;
            ++v11;
            v8 += 64;
          }
          ++i;
        }
        result = v6++;
        if ( v6 >= 12 )
          break;
      }
      if ( v11 != 0 )
      {
        v9 = (_DWORD *)(v8 - 64);
        v3 = dword_828FD8;
        v2 = dword_828FD8 + (v11 << 6);
        dword_828FD8 = v2 + 31;
        LOBYTE(dword_828FD8) = (v2 + 31) & 0xE0;
        if ( dword_828FD8 - dword_828FD0 > dword_828FD4 )
          sub_4010E0(aRenderGettmRam_1);
        *v9 = 0;
        return sub_510B20(v3, v9);
      }
    }
  }
  return result;
}
