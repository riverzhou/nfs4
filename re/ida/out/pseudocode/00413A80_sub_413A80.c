int __userpurge sub_413A80@<eax>(int a1@<eax>, int a2@<edx>, int a3@<ecx>, int a4@<ebx>, int a5)
{
  int result; // eax
  unsigned int v6; // eax
  int v7; // ecx
  int v8; // eax
  int v9; // eax
  int v10; // eax
  int v11; // eax
  int v12; // eax
  int v13; // eax
  int v14; // eax
  int v15; // eax
  int v16; // eax
  const char *v17; // eax
  int v18; // [esp+0h] [ebp-38h]
  int v19; // [esp+4h] [ebp-34h]
  int v20; // [esp+8h] [ebp-30h]
  int v21; // [esp+Ch] [ebp-2Ch]
  int v22; // [esp+18h] [ebp-20h]
  int v26; // [esp+30h] [ebp-8h]
  int v27; // [esp+34h] [ebp-4h]

  result = dword_5CF098[3 * dword_5CCB98[9 * a5]];
  v27 = result;
  if ( dword_5AEBF4 != 0 )
  {
    result = dword_5CCB94;
    if ( *(_DWORD *)(dword_5CCB94 + 8 * a4) != -1 )
    {
      v6 = sub_5474D8(dword_5CCB94 + 8 * a4, 8 * a4);
      v26 = v6 % *(_DWORD *)(v7 + 4) + *(_DWORD *)(dword_5CCB94 + 8 * a4);
      v22 = 5;
      if ( a2 != 0 )
      {
        if ( a2 == 2 )
        {
          v18 = v6 % *(_DWORD *)(v7 + 4) + *(_DWORD *)(dword_5CCB94 + 8 * a4);
          v22 = 6;
          v21 = 0;
          v20 = 64;
        }
        else
        {
          switch ( *(_DWORD *)(a3 + 1736) % 8 )
          {
            case 0:
              if ( *(_DWORD *)(dword_5CCB94 + 8 * a4 + 4) == 98 )
                v9 = dword_5CCBA4[9 * a5];
              else
                v9 = v6 % *(_DWORD *)(v7 + 4) + *(_DWORD *)(dword_5CCB94 + 8 * a4);
              v18 = v9;
              v20 = 64;
              break;
            case 1:
              if ( *(_DWORD *)(dword_5CCB94 + 8 * a4 + 4) == 98 )
                v10 = dword_5CCBB4[9 * a5];
              else
                v10 = v26 + 32;
              v18 = v10;
              v20 = 64;
              break;
            case 2:
              if ( *(_DWORD *)(dword_5CCB94 + 8 * a4 + 4) == 98 )
                v11 = dword_5CCBAC[9 * a5];
              else
                v11 = v26 + 16;
              v18 = v11;
              v20 = 64;
              break;
            case 3:
              if ( *(_DWORD *)(dword_5CCB94 + 8 * a4 + 4) == 98 )
                v12 = dword_5CCBA4[9 * a5];
              else
                v12 = v6 % *(_DWORD *)(v7 + 4) + *(_DWORD *)(dword_5CCB94 + 8 * a4);
              v18 = v12;
              v20 = 80;
              break;
            case 4:
              if ( *(_DWORD *)(dword_5CCB94 + 8 * a4 + 4) == 98 )
                v13 = dword_5CCBB4[9 * a5];
              else
                v13 = v26 + 32;
              v18 = v13;
              v20 = 80;
              break;
            case 5:
              if ( *(_DWORD *)(dword_5CCB94 + 8 * a4 + 4) == 98 )
                v14 = dword_5CCBAC[9 * a5];
              else
                v14 = v26 + 16;
              v18 = v14;
              v20 = 80;
              break;
            case 6:
              if ( *(_DWORD *)(dword_5CCB94 + 8 * a4 + 4) == 98 )
                v15 = dword_5CCBA4[9 * a5];
              else
                v15 = v6 % *(_DWORD *)(v7 + 4) + *(_DWORD *)(dword_5CCB94 + 8 * a4);
              v18 = v15;
              v20 = 64;
              break;
            case 7:
              if ( *(_DWORD *)(dword_5CCB94 + 8 * a4 + 4) == 98 )
                v16 = dword_5CCBAC[9 * a5];
              else
                v16 = v26 + 16;
              v18 = v16;
              v20 = 64;
              break;
            default:
              break;
          }
          v21 = 0x3FFF;
        }
        v19 = 127;
      }
      else
      {
        if ( *(_DWORD *)(dword_5CCB94 + 8 * a4 + 4) == 98 )
          v8 = dword_5CCB9C[9 * a5];
        else
          v8 = v6 % *(_DWORD *)(v7 + 4) + *(_DWORD *)(dword_5CCB94 + 8 * a4);
        v18 = v8;
        v21 = 49152;
        v20 = 64;
        v19 = 115;
      }
      if ( v27 < 0 )
      {
        if ( strrchr_() != 0 )
          v17 = (const char *)(strrchr_() + 1);
        else
          v17 = aNfs4GameAiradi_22;
        sub_4010E0("AMF=%d %s(%d) IPspch speech bank for Car%d did not get loaded!", 15, v17, 1263, a5);
      }
      return sub_525210(v18, v19, v20, v21, v27, a1, v22, a3);
    }
  }
  return result;
}
