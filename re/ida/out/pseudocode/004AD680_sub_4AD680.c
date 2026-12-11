int __userpurge sub_4AD680@<eax>(int result@<eax>, int a2@<edx>, int a3@<ecx>, int a4@<ebx>, int a5)
{
  int v5; // ecx
  char *v6; // esi
  char *v7; // edi
  char v8; // al
  char v9; // al
  char *v10; // esi
  char *v11; // edi
  char v12; // al
  char v13; // al
  char *v14; // esi
  char *v15; // edi
  char v16; // al
  char v17; // al
  char *v18; // esi
  char *v19; // edi
  char v20; // al
  char v21; // al
  _BYTE v22[16]; // [esp+0h] [ebp-28h] BYREF
  int v23; // [esp+10h] [ebp-18h]
  int v24; // [esp+14h] [ebp-14h]
  int v25; // [esp+18h] [ebp-10h]
  int v26; // [esp+1Ch] [ebp-Ch]
  int v27; // [esp+20h] [ebp-8h]
  int v28; // [esp+24h] [ebp-4h]

  v25 = result;
  v23 = a2;
  v24 = a4;
  v27 = a3;
  if ( a2 != 0 )
  {
    if ( strcmp_(a3, aOpcars_2) == 0 )
      result = v25 - 5;
    else
      result = strcmp_(v5, aOwned) == 0 ? dword_679588[v25] : v25;
    v26 = result;
    if ( result >= 0 )
    {
      result = sub_473030();
      v28 = result;
      if ( result >= 0 && v28 <= 3 )
      {
        if ( a5 != 0 )
        {
          sub_49DBA0(0.30000001);
          sub_530080(0);
          sub_49F990(1, -16032824);
          return sub_49DBA0(0.0);
        }
        else
        {
          switch ( v28 )
          {
            case 0:
              v6 = aAaa;
              v7 = v22;
              do
              {
                v8 = *v6;
                *v7 = *v6;
                if ( v8 == 0 )
                  break;
                v9 = v6[1];
                v6 += 2;
                v7[1] = v9;
                v7 += 2;
              }
              while ( v9 != 0 );
              goto LABEL_28;
            case 1:
              v10 = aAa;
              v11 = v22;
              do
              {
                v12 = *v10;
                *v11 = *v10;
                if ( v12 == 0 )
                  break;
                v13 = v10[1];
                v10 += 2;
                v11[1] = v13;
                v11 += 2;
              }
              while ( v13 != 0 );
              goto LABEL_28;
            case 2:
              v14 = aA;
              v15 = v22;
              do
              {
                v16 = *v14;
                *v15 = *v14;
                if ( v16 == 0 )
                  break;
                v17 = v14[1];
                v14 += 2;
                v15[1] = v17;
                v15 += 2;
              }
              while ( v17 != 0 );
              goto LABEL_28;
            case 3:
              v18 = aB_1;
              v19 = v22;
              do
              {
                v20 = *v18;
                *v19 = *v18;
                if ( v20 == 0 )
                  break;
                v21 = v18[1];
                v18 += 2;
                v19[1] = v21;
                v19 += 2;
              }
              while ( v21 != 0 );
LABEL_28:
              sub_49DBA0(0.30000001);
              sub_49F990(1, -16032824);
              result = sub_49DBA0(0.0);
              break;
            default:
              return result;
          }
        }
      }
    }
  }
  return result;
}
