int __userpurge sub_436430@<eax>(
        _DWORD *a1@<eax>,
        int a2@<edx>,
        int a3@<ecx>,
        int a4@<ebx>,
        int a5,
        int a6,
        int a7,
        int a8)
{
  int v9; // ecx
  int v10; // eax
  int v11; // eax
  int v12; // eax
  int v15; // [esp+24h] [ebp-2Ch]
  int v16; // [esp+28h] [ebp-28h]
  int v17; // [esp+28h] [ebp-28h]
  int v18; // [esp+28h] [ebp-28h]
  int v19; // [esp+28h] [ebp-28h]
  int v20; // [esp+28h] [ebp-28h]
  int v21; // [esp+28h] [ebp-28h]
  int v22; // [esp+28h] [ebp-28h]
  int v23; // [esp+28h] [ebp-28h]
  int v24; // [esp+28h] [ebp-28h]
  int v25; // [esp+2Ch] [ebp-24h]
  int i; // [esp+2Ch] [ebp-24h]
  int v27; // [esp+30h] [ebp-20h]
  int v28; // [esp+34h] [ebp-1Ch]
  int v29; // [esp+3Ch] [ebp-14h]
  float v30; // [esp+40h] [ebp-10h]
  int v31; // [esp+44h] [ebp-Ch]
  int v32; // [esp+48h] [ebp-8h]

  v16 = 0;
  v15 = dword_828FD8;
  dword_828FD8 += 28 * a2 + 31;
  LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
  if ( dword_828FD8 - dword_828FD0 <= dword_828FD4 )
  {
    if ( v15 != 0 )
    {
      v25 = 0;
      v27 = 0;
      while ( v25 < dword_661A60 )
      {
        v28 = dword_661A88[v25];
        if ( *(_DWORD *)(v28 + 2316) != 0 && (*(_BYTE *)(v28 + 504) & 0x40) == 0 && *(_BYTE *)(v28 + 4) != 0 )
        {
          v9 = *(_DWORD *)(v28 + 252) - a4;
          if ( v9 <= 0 )
            v9 = a4 - *(_DWORD *)(v28 + 252);
          if ( v9 < 3 || v9 > dword_655B9C - 2 || (v10 = sub_4392D0()) != 0 )
            v10 = 1;
          if ( v10 != 0 )
          {
            *(float *)&v29 = (*(float *)(v28 + 16) - *(float *)&dword_5E05B4[378 * a4 + 32])
                           * (*(float *)(v28 + 16) - *(float *)&dword_5E05B4[378 * a4 + 32])
                           + (*(float *)(v28 + 8) - *(float *)&dword_5E05B4[378 * a4 + 30])
                           * (*(float *)(v28 + 8) - *(float *)&dword_5E05B4[378 * a4 + 30]);
            if ( v29 <= 1185925120 )
            {
              if ( (*(_BYTE *)(v28 + 504) & 0x20) != 0 && *(_DWORD *)(v28 + 1772) != 0 && *(_DWORD *)(v28 + 1892) != 0 )
              {
                sub_4337D0(1.0, (int)a1);
                sub_432FE0(a3);
                sub_433950();
                sub_433950();
                sub_433950();
                sub_433950();
                sub_433950();
              }
              if ( *(_DWORD *)(v28 + 1524) != 0 && *(_DWORD *)(v28 + 1644) != 0 )
              {
                v30 = 1.0 - (double)v27 / (double)dword_661A60 * flt_5928B9;
                sub_4337D0(v30, (int)a1);
                sub_432FE0(a3);
                v17 = sub_433EA0(a1, a4, v15, a8, (int *)(a5 + 20), (int *)(a6 + 20)) + v16;
                v18 = sub_433EA0(a1, a4, v15, a8 + 1, (int *)(a5 + 20), (int *)(a6 + 20)) + v17;
                v19 = sub_433EA0(a1, a4, v15, 7, (int *)(a5 + 20), (int *)(a6 + 20)) + v18;
                v20 = sub_433EA0(a1, a4, v15, 8, (int *)(a5 + 20), (int *)(a6 + 20)) + v19;
                v16 = sub_433EA0(a1, a4, v15, 9, (int *)(a5 + 20), (int *)(a6 + 20)) + v20;
                if ( a8 == 4 )
                  v16 += sub_433EA0(a1, a4, v15, 6, (int *)(a5 + 20), (int *)(a6 + 20));
                ++v27;
              }
            }
          }
        }
        ++v25;
      }
      for ( i = 0; i < dword_681DD8; ++i )
      {
        v31 = dword_681DD4[i];
        v32 = *(_DWORD *)(v31 + 668);
        if ( v32 != 0 && *(_BYTE *)(v31 + 4) != 0 && (*(_BYTE *)(v31 + 496) & 1) != 0 )
        {
          v11 = *(_DWORD *)(v32 + 252) - a4;
          if ( v11 <= 0 )
            v11 = a4 - *(_DWORD *)(v32 + 252);
          if ( v11 < 3 || v11 > dword_655B9C - 2 || (v12 = sub_4392D0()) != 0 )
            v12 = 1;
          if ( v12 != 0 )
          {
            sub_4337D0(1.0, (int)a1);
            sub_432FE0(a3);
            v21 = sub_433EA0(a1, a4, v15, a8, (int *)(a5 + 20), (int *)(a6 + 20)) + v16;
            v22 = sub_433EA0(a1, a4, v15, a8 + 1, (int *)(a5 + 20), (int *)(a6 + 20)) + v21;
            v23 = sub_433EA0(a1, a4, v15, 7, (int *)(a5 + 20), (int *)(a6 + 20)) + v22;
            v24 = sub_433EA0(a1, a4, v15, 8, (int *)(a5 + 20), (int *)(a6 + 20)) + v23;
            v16 = sub_433EA0(a1, a4, v15, 9, (int *)(a5 + 20), (int *)(a6 + 20)) + v24;
            if ( a8 == 4 )
              v16 += sub_433EA0(a1, a4, v15, 6, (int *)(a5 + 20), (int *)(a6 + 20));
          }
        }
      }
    }
    return v16;
  }
  else
  {
    sub_4010E0(aRenderGettmRam);
    return 0;
  }
}
