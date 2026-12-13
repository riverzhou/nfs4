int sub_41BD90()
{
  int result; // eax
  int v1; // esi
  int v2; // ecx
  int v3; // ebx
  __int16 v4; // bx
  __int16 v5; // bx
  int v6; // eax
  __int16 v7; // ax
  wchar_t v8; // ax
  char v9; // bl
  wchar_t *v10; // eax
  wchar_t *v11; // edx
  wchar_t v12; // ax
  wchar_t *v13; // eax
  wchar_t v14; // ax
  wchar_t *v15; // eax
  wchar_t v16; // ax
  int v17; // eax
  int i; // [esp+0h] [ebp-2Ch]
  int k; // [esp+0h] [ebp-2Ch]
  int m; // [esp+0h] [ebp-2Ch]
  int n; // [esp+0h] [ebp-2Ch]
  int ii; // [esp+0h] [ebp-2Ch]
  int jj; // [esp+0h] [ebp-2Ch]
  int kk; // [esp+0h] [ebp-2Ch]
  int j; // [esp+4h] [ebp-28h]
  int v26; // [esp+4h] [ebp-28h]
  int v27; // [esp+8h] [ebp-24h]
  int v28; // [esp+Ch] [ebp-20h]
  wchar_t *v29; // [esp+10h] [ebp-1Ch]
  int v30; // [esp+14h] [ebp-18h]
  int mm; // [esp+18h] [ebp-14h]
  int v32; // [esp+1Ch] [ebp-10h]
  int v33; // [esp+20h] [ebp-Ch]
  int v34; // [esp+24h] [ebp-8h]
  int v35; // [esp+24h] [ebp-8h]
  __int16 v36; // [esp+24h] [ebp-8h]
  char v37; // [esp+28h] [ebp-4h]
  char v38; // [esp+28h] [ebp-4h]

  switch ( dword_7C4CE4 )
  {
    case 0:
      v29 = (wchar_t *)&unk_5AD058;
      v27 = 11;
      break;
    case 1:
      v29 = (wchar_t *)&unk_5AD228;
      v27 = 10;
      break;
    case 2:
      v29 = (wchar_t *)&unk_5ACEB8;
      v27 = 13;
      break;
    case 3:
      v29 = (wchar_t *)&unk_5AD108;
      v27 = 8;
      break;
    case 4:
      v29 = (wchar_t *)&unk_5AD2C8;
      v27 = 11;
      break;
    case 5:
      v29 = aJ;
      v27 = 10;
      break;
    case 6:
      v29 = a8;
      v27 = 13;
      break;
    case 10:
      v29 = (wchar_t *)&unk_5AD378;
      v27 = 11;
      break;
    case 11:
      v29 = (wchar_t *)&unk_5AD4E8;
      v27 = 22;
      break;
    case 12:
      v29 = (wchar_t *)&unk_5AD778;
      v27 = 15;
      break;
    case 13:
      v29 = (wchar_t *)&unk_5AD988;
      v27 = 15;
      break;
    case 14:
      v29 = (wchar_t *)&unk_5AD428;
      v27 = 12;
      break;
    case 15:
      v29 = (wchar_t *)&unk_5AD648;
      v27 = 19;
      break;
    case 16:
      v29 = (wchar_t *)&unk_5AD868;
      v27 = 18;
      break;
    case 17:
      v29 = (wchar_t *)&unk_5ADA78;
      v27 = 12;
      break;
    case 18:
      v29 = (wchar_t *)&unk_5ADB38;
      v27 = 26;
      break;
    default:
      v29 = nullptr;
      v27 = 0;
      break;
  }
  result = sub_545990();
  v1 = dword_65A9D0;
  v2 = result;
  for ( i = 0; v1 > i; ++i )
  {
    *(_BYTE *)(v2 + 4 * i + 3) = 0;
    *(_BYTE *)(v2 + 4 * i + 2) = 1;
    *(_WORD *)(v2 + 4 * i) = -1;
    result = i;
  }
  if ( v27 > 0 )
  {
    result = (__int16)v29[8 * v27 - 7];
    if ( v1 >= result )
    {
      for ( j = 0; j < v27; ++j )
      {
        for ( k = (__int16)v29[8 * j]; *(int *)&v29[8 * j] >> 16 > k; ++k )
        {
          *(_BYTE *)(v2 + 4 * k + 3) = j + 1;
          *(_BYTE *)(v2 + 4 * k + 2) = 0;
        }
      }
      v34 = 1;
      v37 = 1;
      for ( m = 0; v1 > m; ++m )
      {
        v3 = v2 + 4 * m;
        if ( *(_BYTE *)(v3 + 2) != 0 )
        {
          *(_BYTE *)(v3 + 3) = v37;
          v4 = v34++;
          *(_WORD *)(v2 + 4 * m) = v4;
        }
        else
        {
          v37 = *(_BYTE *)(v3 + 3);
          v34 = 1;
        }
      }
      v35 = 1024;
      v28 = 0;
      v38 = v27;
      for ( n = v1 - 1; n >= 0; --n )
      {
        if ( *(__int16 *)(v2 + 4 * n) <= 0 )
        {
          v35 = 1;
          v28 = 0;
          v38 = *(_BYTE *)(v2 + 4 * n + 3);
        }
        else
        {
          if ( v28 == 0 )
            v28 = (*(__int16 *)(v2 + 4 * n) + 1) / 2;
          if ( *(__int16 *)(v2 + 4 * n) > v28 )
          {
            *(_BYTE *)(v2 + 4 * n + 3) = v38;
            v5 = v35++;
            *(_WORD *)(v2 + 4 * n) = v5;
          }
        }
      }
      for ( ii = 0; ; ++ii )
      {
        if ( v1 - 1 <= ii )
        {
          for ( jj = 0; v1 > jj; ++jj )
          {
            v26 = *(unsigned __int8 *)(v2 + 4 * jj + 3) - 1;
            v9 = *(_BYTE *)(v2 + 4 * jj + 2);
            v10 = &v29[8 * v26];
            v11 = (wchar_t *)(v2 + 4 * jj);
            if ( v9 != 0 )
            {
              if ( v9 == 1 )
              {
                if ( (jj & 1) != 0 )
                  v12 = v10[4];
                else
                  v12 = v10[5];
                *v11 = v12;
              }
              else if ( v29[8 * v26 + 6] == 0xFFFF )
              {
                *(_BYTE *)(v2 + 4 * jj + 2) = 1;
                v15 = &v29[8 * v26];
                if ( (jj & 1) != 0 )
                  v16 = v15[4];
                else
                  v16 = v15[5];
                *(_WORD *)(v2 + 4 * jj) = v16;
              }
              else
              {
                v13 = &v29[8 * v26];
                if ( (jj & 1) != 0 )
                  v14 = v13[6];
                else
                  v14 = v13[7];
                *(_WORD *)(4 * jj + v2) = v14;
              }
            }
            else
            {
              if ( (jj & 1) != 0 )
                v8 = v10[2];
              else
                v8 = v10[3];
              *v11 = v8;
            }
            if ( *(_BYTE *)(dword_64F1A4 + 84 * jj + 80) == 2 || *(_BYTE *)(dword_64F1A4 + 84 * jj + 81) == 2 )
              *(_BYTE *)(v2 + 4 * jj + 1) |= 2u;
          }
          result = 0;
          v30 = 0;
          for ( kk = 0; v1 > kk; ++kk )
          {
            v17 = 4 * kk;
            if ( v30 != 0 )
            {
              if ( (*(_BYTE *)(v2 + v17 + 1) & 2) != 0 )
              {
                ++v33;
              }
              else
              {
                if ( v33 - v32 < 20 )
                {
                  for ( mm = v32; mm <= v33; ++mm )
                    *(_BYTE *)(v2 + 4 * mm + 1) &= ~2u;
                }
                v30 = 0;
              }
            }
            else if ( (*(_BYTE *)(v2 + v17 + 1) & 2) != 0 )
            {
              v30 = 1;
              v33 = kk;
              v32 = kk;
            }
            result = kk;
          }
          break;
        }
        if ( *(__int16 *)(v2 + 4 * ii) > 0 )
        {
          v7 = *(_WORD *)(v2 + 4 * ii);
          v36 = v7;
          if ( dword_5ACEB4 == 1 )
          {
            if ( v7 <= 500 )
            {
              if ( v7 > 375 )
              {
                *(_BYTE *)(v2 + 4 * ii + 2) = 8;
                continue;
              }
              if ( v7 > 250 )
              {
                *(_BYTE *)(v2 + 4 * ii + 2) = 7;
                continue;
              }
              v6 = v2 + 4 * ii;
              if ( v36 > 125 )
              {
                *(_BYTE *)(v6 + 2) = 6;
                continue;
              }
LABEL_52:
              *(_BYTE *)(v6 + 2) = 1;
              continue;
            }
            *(_BYTE *)(v2 + 4 * ii + 2) = 9;
          }
          else if ( v7 <= 402 )
          {
            if ( v7 <= 301 )
            {
              if ( v7 <= 201 )
              {
                v6 = v2 + 4 * ii;
                if ( v36 <= 100 )
                  goto LABEL_52;
                *(_BYTE *)(v6 + 2) = 2;
              }
              else
              {
                *(_BYTE *)(v2 + 4 * ii + 2) = 3;
              }
            }
            else
            {
              *(_BYTE *)(v2 + 4 * ii + 2) = 4;
            }
          }
          else
          {
            *(_BYTE *)(v2 + 4 * ii + 2) = 5;
          }
        }
      }
    }
  }
  dword_65A9D0 = v1;
  dword_5CD09C = v2;
  return result;
}
